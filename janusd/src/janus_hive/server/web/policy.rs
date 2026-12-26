// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use rcgen::{
	CertificateParams, CertificateSigningRequestParams as Csr, ExtendedKeyUsagePurpose as Eku, IsCa,
	KeyUsagePurpose as Ku, SanType,
};
use std::net::IpAddr;
use time::{Duration, OffsetDateTime};

fn allowed(name: &SanType) -> bool {
	match name {
		SanType::DnsName(n) => n.as_str() == "localhost",
		SanType::IpAddress(IpAddr::V4(a)) => {
			a.is_private() || a.is_loopback() || matches!(a.octets(), [100, 64..=127, ..])
		}
		SanType::IpAddress(IpAddr::V6(a)) => a.is_unique_local() || a.is_loopback(),
		_ => false,
	}
}

/// rcgen verifies proof of possession. Rebuild every field except the vetted SANs and key.
pub(super) fn parse(pem: &str) -> Result<Csr> {
	if !pem.starts_with("-----BEGIN CERTIFICATE REQUEST-----") || pem.matches("-----BEGIN").count() != 1 {
		return Err("expected one web CSR".into());
	}
	let mut req = Csr::from_pem(pem)?;
	let p = req.params;
	if !(1..=64).contains(&p.subject_alt_names.len())
		|| !p.subject_alt_names.iter().all(allowed)
		|| matches!(p.is_ca, IsCa::Ca(_))
		|| p.key_usages.iter().any(|u| *u != Ku::DigitalSignature)
		|| p.extended_key_usages.iter().any(|u| *u != Eku::ServerAuth)
	{
		return Err("invalid web identity".into());
	}
	let mut leaf = CertificateParams::default();
	let mut serial = vec![0; 16];
	aws_lc_rs::rand::fill(&mut serial)?;
	serial[0] |= 1;
	leaf.serial_number = Some(serial.into());
	leaf.distinguished_name.push(rcgen::DnType::CommonName, "Janus Web");
	leaf.subject_alt_names = p.subject_alt_names;
	leaf.not_before = OffsetDateTime::now_utc() - Duration::minutes(5);
	leaf.not_after = leaf.not_before + Duration::days(90);
	leaf.extended_key_usages = vec![Eku::ServerAuth];
	leaf.key_usages = vec![Ku::DigitalSignature];
	leaf.is_ca = IsCa::ExplicitNoCa;
	leaf.use_authority_key_identifier_extension = true;
	req.params = leaf;
	Ok(req)
}
