// SPDX-License-Identifier: GPL-3.0-or-later
//! One invitation per issuer.
use super::{Code, Json, Result};
use crate::janus_catalog::devices::Counter;
use crate::{
	configuration::Server,
	janus_catalog::{secret, tls},
};
use axum::extract::ConnectInfo;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::Duration;
mod pending;
pub(crate) use pending::{gate, invalidate};
mod receive;
mod ticket;
pub(crate) use receive::accept;

#[derive(Serialize, Deserialize)]
pub(super) struct Ticket {
	pub server: String,
	pub addr: SocketAddr,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub host: Option<String>,
	pub ca: String,
	pub code: String,
}
/// Only a newly provisioned server can supply an initial settings snapshot.
pub(crate) fn make(c: Server, initial: Option<String>) -> Result<String> {
	let mut nonce = [0u8; 32];
	aws_lc_rs::rand::fill(&mut nonce).map_err(|_| "entropy unavailable")?;
	let code = B64.encode(nonce);
	let addr = c.bind.as_ref().ok_or("bind required")?.parse()?;
	let ticket = Ticket {
		code: code.clone(),
		server: c.name.clone(),
		addr,
		host: super::directory::contact::local(addr),
		ca: String::from_utf8(secret::read("ca.pem")?)?,
	};
	let key = B64.encode(serde_json::to_vec(&ticket)?);
	let tls = tls::server(&c.members, true)?;
	crate::janus_host::publish_invitation(&c, || pending::set(code, tls, initial))?;
	Ok(key)
}
pub(super) async fn issue(ConnectInfo(peer): ConnectInfo<Counter>) -> std::result::Result<Json<String>, Code> {
	let c = Server::load().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	if c.revoked.contains(&peer.1) {
		return Err(Code::FORBIDDEN);
	}
	make(c, None).map(Json).map_err(|_| Code::SERVICE_UNAVAILABLE)
}

/// Only the serialized membership writer may commit the verified invitation.
pub(crate) fn consume(code: &str) -> Result<Option<String>> {
	pending::check(code, true)
}
