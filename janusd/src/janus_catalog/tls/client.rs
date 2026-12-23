// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, Result, RootCertStore, TlsConnector, decode, default_provider, key, secret};
use crate::janus_client::file::Identity;
use tokio_rustls::rustls::ClientConfig;
pub(crate) fn client() -> Result<TlsConnector> {
	let mut identity = Identity::new();
	for name in ["ca.pem", "cert.pem", "key.pem"] {
		identity.insert(name.into(), String::from_utf8(secret::read(name)?)?);
	}
	connect(&identity, true)
}
pub(crate) fn connect(identity: &Identity, paired: bool) -> Result<TlsConnector> {
	let bytes = |name: &str| {
		identity
			.get(name)
			.map(String::as_bytes)
			.ok_or("incomplete device credentials")
	};
	let mut roots = RootCertStore::empty();
	for c in decode(bytes("ca.pem")?)? {
		roots.add(c)?
	}
	if roots.is_empty() {
		return Err("missing trust anchor".into());
	}
	let b = ClientConfig::builder_with_provider(default_provider().into())
		.with_safe_default_protocol_versions()?
		.with_root_certificates(roots);
	let cfg = if paired {
		b.with_client_auth_cert(decode(bytes("cert.pem")?)?, key(bytes("key.pem")?)?)?
	} else {
		b.with_no_client_auth()
	};
	Ok(TlsConnector::from(Arc::new(cfg)))
}
