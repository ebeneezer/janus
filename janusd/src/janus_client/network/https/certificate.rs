// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use rcgen::{CertificateParams, ExtendedKeyUsagePurpose, KeyPair, KeyUsagePurpose};
use time::{Duration, OffsetDateTime};
pub(super) fn expires(der: &[u8]) -> Result<i64> {
	let (rest, cert) = x509_parser::parse_x509_certificate(der).map_err(|_| "invalid web certificate")?;
	if !rest.is_empty() || !cert.validity().is_valid() || cert.is_ca() {
		return Err("HTTPS requires a valid end-entity certificate".into());
	}
	Ok(cert.validity().not_after.timestamp())
}
pub(super) fn private(addr: SocketAddr) -> Result<Certificate> {
	let ip = addr.ip().to_canonical();
	let name = if ip.is_unspecified() {
		"127.0.0.1".to_owned()
	} else {
		ip.to_string()
	};
	let mut names = vec!["127.0.0.1".into(), "::1".into(), "localhost".into()];
	if !names.contains(&name) {
		names.push(name.clone())
	}
	let mut params = CertificateParams::new(names)?;
	let now = OffsetDateTime::now_utc();
	params.not_before = now - Duration::minutes(5);
	params.not_after = now + Duration::days(90);
	params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
	params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
	let key = KeyPair::generate()?;
	let chain = params.self_signed(&key)?.pem();
	Ok(Certificate {
		local: true,
		name,
		key: key.serialize_pem(),
		chain,
	})
}
pub(super) fn needs_renewal(pair: &Certificate) -> Result<bool> {
	let pem = crate::janus_catalog::tls::decode(pair.chain.as_bytes())?;
	let cert = pem.first().ok_or("missing certificate")?;
	let (_, x) = x509_parser::parse_x509_certificate(cert).map_err(|_| "bad certificate")?;
	Ok(x.validity().not_after.timestamp() - OffsetDateTime::now_utc().unix_timestamp() <= 7 * 86400)
}
