// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
impl Certificate {
	pub(super) fn pinned(&self, pin: &str) -> bool {
		self.local
			&& !pin.is_empty()
			&& crate::janus_catalog::tls::decode(self.chain.as_bytes())
				.is_ok_and(|v| v.len() == 2 && STANDARD.encode(&v[1]) == pin)
	}
}
impl Endpoint {
	pub(super) fn download(&self) -> Option<Vec<u8>> {
		STANDARD.decode(self.root.as_deref()?).ok()
	}
}
impl Certificate {
	pub(super) fn load(&self) -> Result<Endpoint> {
		let chain = crate::janus_catalog::tls::decode(self.chain.as_bytes())?;
		let until = validate::chain(&chain, self.local)?;
		let leaf = chain.first().ok_or("missing HTTPS identity")?;
		let public = STANDARD.encode(leaf.as_ref()).into();
		let der = Arc::new(leaf.clone());
		let root = chain
			.get(1)
			.filter(|_| self.local)
			.map(|d| STANDARD.encode(d.as_ref()).into());
		let cert = webpki::EndEntityCert::try_from(leaf)?;
		cert.verify_is_valid_for_subject_name(&ServerName::try_from(self.name.as_str())?)?;
		let key = rustls_pemfile::private_key(&mut self.key.as_bytes())?.ok_or("no HTTPS key")?;
		let config = ServerConfig::builder_with_provider(default_provider().into())
			.with_safe_default_protocol_versions()?
			.with_no_client_auth()
			.with_single_cert(chain, key)?;
		Ok(Endpoint {
			leaf: der,
			name: self.name.as_str().into(),
			accept: TlsAcceptor::from(Arc::new(config)),
			until,
			public,
			temporary: self.local && root.is_none(),
			root,
		})
	}
}
