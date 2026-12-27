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
mod consent;
mod cookie;
mod first;
mod qr;
pub(crate) use approval::web_grants;
mod guard;
mod origin;
mod setup;
#[cfg(test)]
mod tests;
pub(crate) use cli::command;
pub(super) use origin::Link;
const PATH: &str = "/api/client/session";

#[derive(Clone)]
pub(super) struct Sessions {
	prior: tokio_util::sync::CancellationToken,
	key: Arc<std::sync::RwLock<hmac::Key>>,
	setup: setup::Slot,
	requests: approval::Requests,
	consent: consent::Slot,
	ticket: Arc<Mutex<Option<(Instant, String, bool)>>>,
	first: Arc<Mutex<Option<first::Grant>>>,
}

impl Sessions {
	pub(super) fn new(cfg: &file::Client) -> Result<Self, BoxError> {
		let key = if !cfg.servers.is_empty()
			&& let Some(secret) = cfg.identity.get("key.pem")
		{
			derive(secret.as_bytes())
		} else if !cfg.servers.is_empty() {
			derive(&crate::janus_catalog::secret::read("key.pem")?)
		} else {
			// A fresh client has no device key. Its session ends on first restart.
			hmac::Key::generate(hmac::HMAC_SHA256, &rand::SystemRandom::new()).map_err(|_| "No web session entropy")?
		};
		Ok(Self {
			prior: Default::default(),
			key: Arc::new(std::sync::RwLock::new(key)),
			setup: Default::default(),
			requests: Default::default(),
			consent: Default::default(),
			ticket: Arc::default(),
			first: Default::default(),
		})
	}

	pub(super) fn protect(
		&self,
		app: Router,
		port: u16,
		h: crate::janus_hive::Hub,
		origin: String,
	) -> Result<Router, BoxError> {
		cli::listen(self.clone(), port, h, origin)?;
		Ok(guard::attach(app, self.clone()))
	}
}

fn derive(secret: &[u8]) -> hmac::Key {
	let key = hmac::Key::new(hmac::HMAC_SHA256, secret);
	let tag = hmac::sign(&key, b"janusd HTTP session v1");
	hmac::Key::new(hmac::HMAC_SHA256, tag.as_ref())
}
