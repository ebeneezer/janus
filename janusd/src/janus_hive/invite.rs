// SPDX-License-Identifier: GPL-3.0-or-later
//! One outstanding invitation per issuer. No credentials in the URL or journal.
use super::{Code, Json, Result};
use crate::{
	configuration::Server,
	janus_catalog::{secret, tls},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use serde::{Deserialize, Serialize};
use std::{
	net::SocketAddr,
	sync::Mutex,
	time::{Duration, Instant},
};
use tokio_rustls::TlsAcceptor;
mod receive;
pub(crate) use receive::accept;

#[derive(Serialize, Deserialize)]
pub(crate) struct Ticket {
	pub server: String,
	pub addr: SocketAddr,
	pub ca: String,
	pub code: String,
}
impl Ticket {
	pub fn parse(key: &str) -> Result<Self> {
		Ok(serde_json::from_slice(&B64.decode(key.trim())?)?)
	}
}
struct Pending {
	code: String,
	end: Instant,
	tls: TlsAcceptor,
}
static CURRENT: Mutex<Option<Pending>> = Mutex::new(None);
pub(crate) fn gate() -> Option<TlsAcceptor> {
	let mut p = CURRENT.lock().ok()?;
	if p.as_ref()?.end <= Instant::now() {
		*p = None;
	}
	p.as_ref().map(|p| p.tls.clone())
}
fn make() -> Result<String> {
	let c = Server::load()?;
	let mut nonce = [0u8; 32];
	aws_lc_rs::rand::fill(&mut nonce).map_err(|_| "entropy unavailable")?;
	let code = B64.encode(nonce);
	let ticket = Ticket {
		code: code.clone(),
		server: c.name,
		addr: c.bind.ok_or("bind required")?.parse()?,
		ca: String::from_utf8(secret::read("ca.pem")?)?,
	};
	let key = B64.encode(serde_json::to_vec(&ticket)?);
	let tls = tls::server(&c.members, true)?;
	*CURRENT.lock().unwrap() = Some(Pending {
		code,
		end: Instant::now() + Duration::from_secs(600),
		tls,
	});
	Ok(key)
}
pub(super) async fn issue() -> std::result::Result<Json<String>, Code> {
	make().map(Json).map_err(|_| Code::SERVICE_UNAVAILABLE)
}

#[cfg(all(test, not(target_os = "android")))]
#[path = "../../../android/src/photo/ticket.rs"]
mod android_ticket;
