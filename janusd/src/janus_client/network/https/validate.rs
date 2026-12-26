// SPDX-License-Identifier: GPL-3.0-or-later
//! Check a renewed identity against system roots (including private enterprise CAs).
use super::*;
use tokio_rustls::rustls::{
	RootCertStore,
	pki_types::{CertificateDer, UnixTime},
};

pub(super) fn chain(chain: &[CertificateDer<'_>], local: bool) -> Result<i64> {
	let (leaf, rest) = chain.split_first().ok_or("no HTTPS certificate")?;
	let mut until = certificate::expires(leaf)?;
	if local && rest.is_empty() {
		return Ok(until);
	}
	let mut roots = RootCertStore::empty();
	if local {
		let [root] = rest else {
			return Err("invalid Hive chain".into());
		};
		roots.add(root.clone().into_owned())?;
	} else {
		roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
	}
	webpki::EndEntityCert::try_from(leaf)?.verify_for_usage(
		default_provider().signature_verification_algorithms.all,
		&roots.roots,
		rest,
		UnixTime::now(),
		webpki::KeyUsage::server_auth(),
		None,
		None,
	)?;
	let mut issuer = x509_parser::parse_x509_certificate(leaf)?.1.issuer().as_raw().to_vec();
	for der in rest {
		let (extra, cert) = x509_parser::parse_x509_certificate(der)?;
		if !extra.is_empty() || issuer != cert.subject().as_raw() || !cert.is_ca() || !cert.validity().is_valid() {
			return Err("invalid intermediate certificate".into());
		}
		until = until.min(cert.validity().not_after.timestamp());
		issuer = cert.issuer().as_raw().to_vec();
	}
	Ok(until)
}
