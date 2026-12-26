// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, WebCa, tls};
use rcgen::{
	BasicConstraints, CertificateParams, CertificateSigningRequestParams, DnType, GeneralSubtree, IsCa, Issuer, KeyPair,
	KeyUsagePurpose, NameConstraints,
};
use time::{Duration, OffsetDateTime};

pub(super) fn generate(secret: &[u8]) -> Result<WebCa> {
	let mut p = CertificateParams::default();
	p.distinguished_name.push(DnType::CommonName, "Janus Hive Web CA");
	p.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
	p.key_usages = vec![KeyUsagePurpose::KeyCertSign];
	p.not_before = OffsetDateTime::now_utc() - Duration::minutes(5);
	p.not_after = p.not_before + Duration::days(3650);
	let mut permitted_subtrees = vec![GeneralSubtree::DnsName("localhost".into())];
	for net in [
		"127.0.0.0/8",
		"10.0.0.0/8",
		"172.16.0.0/12",
		"192.168.0.0/16",
		"100.64.0.0/10",
		"::1/128",
		"fc00::/7",
	] {
		permitted_subtrees.push(GeneralSubtree::IpAddress(net.parse().map_err(|_| "invalid network")?));
	}
	p.name_constraints = Some(NameConstraints {
		permitted_subtrees,
		excluded_subtrees: vec![],
	});
	let key = KeyPair::generate()?;
	let root = p.self_signed(&key)?.pem();
	Ok(WebCa::Issuer {
		key: super::wrap::seal(secret, &root, &key)?,
		root,
		confirmed: Default::default(),
	})
}

pub(super) fn sign(root: &str, key: &str, req: CertificateSigningRequestParams, secret: &[u8]) -> Result<String> {
	let key = super::wrap::open(secret, root, key)?;
	let chain = tls::decode(root.as_bytes())?;
	let [der] = chain.as_slice() else {
		return Err("invalid root".into());
	};
	let (_, ca) = x509_parser::parse_x509_certificate(der)?;
	if !ca.is_ca()
		|| ca.public_key().subject_public_key.data != key.public_key_raw()
		|| ca.validity().not_after.timestamp() < req.params.not_after.unix_timestamp()
	{
		return Err("invalid web authority".into());
	}
	Ok(req.signed_by(&Issuer::from_ca_cert_der(der, key)?)?.pem())
}
