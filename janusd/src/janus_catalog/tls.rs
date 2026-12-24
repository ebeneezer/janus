// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, secret};
use std::{env, io, path::PathBuf, sync::Arc};
use tokio_rustls::{
	TlsAcceptor, TlsConnector,
	rustls::{
		RootCertStore, ServerConfig,
		crypto::aws_lc_rs::default_provider,
		pki_types::{CertificateDer, PrivateKeyDer},
		server::WebPkiClientVerifier,
	},
};
mod client;
mod peer;
pub(crate) use client::{client, connect};
pub(crate) use peer::{for_host, outbound};
pub(crate) fn decode(pem: &[u8]) -> Result<Vec<CertificateDer<'static>>> {
	Ok(rustls_pemfile::certs(&mut &pem[..]).collect::<std::io::Result<_>>()?)
}
pub(super) fn certs(name: &str) -> Result<Vec<CertificateDer<'static>>> {
	decode(&secret::read(name)?)
}
fn key(pem: &[u8]) -> Result<PrivateKeyDer<'static>> {
	rustls_pemfile::private_key(&mut &pem[..])?.ok_or_else(|| "missing identity".into())
}
pub(crate) fn server(m: &crate::janus_client::file::Identity, join: bool) -> Result<TlsAcceptor> {
	let builder =
		ServerConfig::builder_with_provider(default_provider().into()).with_safe_default_protocol_versions()?;
	let builder = {
		let mut roots = RootCertStore::empty();
		for c in certs("ca.pem")? {
			roots.add(c)?
		}
		for pem in m.values() {
			roots.add(decode(pem.as_bytes())?.pop().ok_or("empty pin")?)?
		}
		let verify = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), default_provider().into());
		let verify = if join { verify.allow_unauthenticated() } else { verify }.build()?;
		builder.with_client_cert_verifier(verify)
	};
	Ok(TlsAcceptor::from(Arc::new(builder.with_single_cert(
		certs("cert.pem")?,
		key(&secret::read("key.pem")?)?,
	)?)))
}
pub(crate) fn credential(file: &str) -> io::Result<PathBuf> {
	let dir = env::var_os("CREDENTIALS_DIRECTORY").ok_or_else(|| io::Error::other("missing credential directory"))?;
	Ok(PathBuf::from(dir).join(file))
}
