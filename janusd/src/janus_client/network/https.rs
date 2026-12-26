// SPDX-License-Identifier: GPL-3.0-or-later
//! Only the browser listener uses this identity. Never share the Hive mTLS key.
use super::{BoxError, SocketAddr, file};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio_rustls::{
	TlsAcceptor,
	rustls::{ServerConfig, crypto::aws_lc_rs::default_provider, pki_types::ServerName},
};
pub(crate) mod acme;
mod certificate;
mod rotate;
mod validate;
pub(super) use rotate::serve;
pub(super) type Live = tokio::sync::watch::Receiver<Option<Endpoint>>;
pub(super) type Result<T> = std::result::Result<T, BoxError>;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Certificate {
	pub name: String,
	#[serde(default)]
	local: bool,
	pub chain: String,
	pub key: String,
}
#[derive(Clone)]
pub(super) struct Endpoint {
	pub name: Arc<str>,
	pub accept: TlsAcceptor,
	pub until: i64,
	pub public: Arc<str>,
}
impl Certificate {
	pub(super) fn load(&self) -> Result<Endpoint> {
		let chain = crate::janus_catalog::tls::decode(self.chain.as_bytes())?;
		let until = validate::chain(&chain, self.local)?;
		let leaf = chain.first().ok_or("missing HTTPS identity")?;
		let public = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, leaf.as_ref()).into();
		let cert = webpki::EndEntityCert::try_from(leaf)?;
		cert.verify_is_valid_for_subject_name(&ServerName::try_from(self.name.as_str())?)?;
		let key = rustls_pemfile::private_key(&mut self.key.as_bytes())?.ok_or("no HTTPS key")?;
		let config = ServerConfig::builder_with_provider(default_provider().into())
			.with_safe_default_protocol_versions()?
			.with_no_client_auth()
			.with_single_cert(chain, key)?;
		Ok(Endpoint {
			name: self.name.as_str().into(),
			accept: TlsAcceptor::from(Arc::new(config)),
			until,
			public,
		})
	}
}
