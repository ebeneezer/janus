// SPDX-License-Identifier: GPL-3.0-or-later
//! Only this Linux listener issues browser sessions.
use super::{BoxError, Router, file};
use aws_lc_rs::{hmac, rand};
use std::{
	sync::{Arc, Mutex},
	time::Instant,
};
mod approval;
mod cli;
mod cookie;
pub(crate) use approval::web_grants;
mod guard;
mod origin;
#[cfg(test)]
mod tests;
pub(crate) use cli::code;
pub(super) use origin::Link;
const PATH: &str = "/api/client/session";

#[derive(Clone)]
pub(super) struct Sessions {
	key: hmac::Key,
	requests: approval::Requests,
	ticket: Arc<Mutex<Option<(Instant, String)>>>,
}

impl Sessions {
	pub(super) fn new(cfg: &file::Client) -> Result<Self, BoxError> {
		let key = if let Some(secret) = cfg.identity.get("key.pem") {
			derive(secret.as_bytes())
		} else if !cfg.servers.is_empty() {
			derive(&crate::janus_catalog::secret::read("key.pem")?)
		} else {
			// A fresh client has no device key. Its session ends on first restart.
			hmac::Key::generate(hmac::HMAC_SHA256, &rand::SystemRandom::new()).map_err(|_| "No web session entropy")?
		};
		Ok(Self {
			key,
			requests: Default::default(),
			ticket: Arc::default(),
		})
	}

	pub(super) fn protect(&self, app: Router, port: u16) -> Result<Router, BoxError> {
		cli::listen(self.clone(), port)?;
		Ok(guard::attach(app, self.clone()))
	}
}

fn derive(secret: &[u8]) -> hmac::Key {
	let key = hmac::Key::new(hmac::HMAC_SHA256, secret);
	let tag = hmac::sign(&key, b"janusd web session v1");
	hmac::Key::new(hmac::HMAC_SHA256, tag.as_ref())
}
