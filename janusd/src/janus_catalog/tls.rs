// SPDX-License-Identifier: GPL-3.0-or-later
use std::{fs::File, io::BufReader, sync::Arc};
use tokio_rustls::{
	TlsAcceptor, TlsConnector,
	rustls::{
		ClientConfig, RootCertStore, ServerConfig,
		crypto::aws_lc_rs::default_provider,
		pki_types::{CertificateDer, PrivateKeyDer},
		server::WebPkiClientVerifier,
	},
};

use super::Result;
use std::{env, io, path::PathBuf};

pub(super) fn certs(name: &str) -> Result<Vec<CertificateDer<'static>>> {
	Ok(rustls_pemfile::certs(&mut BufReader::new(File::open(credential(name)?)?)).collect::<std::io::Result<_>>()?)
}
fn roots() -> Result<RootCertStore> {
	let mut store = RootCertStore::empty();
	for c in certs("ca.pem")? {
		store.add(c)?;
	}
	Ok(store)
}
fn key() -> Result<PrivateKeyDer<'static>> {
	rustls_pemfile::private_key(&mut BufReader::new(File::open(credential("key.pem")?)?))?
		.ok_or_else(|| "missing identity".into())
}
pub(super) fn server() -> Result<TlsAcceptor> {
	let verify = WebPkiClientVerifier::builder_with_provider(Arc::new(roots()?), default_provider().into()).build()?;
	let cfg = ServerConfig::builder_with_provider(default_provider().into())
		.with_safe_default_protocol_versions()?
		.with_client_cert_verifier(verify)
		.with_single_cert(certs("cert.pem")?, key()?)?;
	Ok(TlsAcceptor::from(Arc::new(cfg)))
}
pub(super) fn client() -> Result<TlsConnector> {
	let cfg = ClientConfig::builder_with_provider(default_provider().into())
		.with_safe_default_protocol_versions()?
		.with_root_certificates(roots()?)
		.with_client_auth_cert(certs("cert.pem")?, key()?)?;
	Ok(TlsConnector::from(Arc::new(cfg)))
}
pub(crate) fn credential(file: &str) -> io::Result<PathBuf> {
	let dir = env::var_os("CREDENTIALS_DIRECTORY").ok_or_else(|| io::Error::other("missing credential directory"))?;
	Ok(PathBuf::from(dir).join(file))
}
