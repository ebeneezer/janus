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
pub(crate) use pending::check as verify_code;
pub(crate) use pending::{gate, invalidate};
mod receive;
mod ticket;
pub(crate) use receive::accept;

#[derive(Serialize, Deserialize)]
pub(crate) struct Ticket {
	pub server: String,
	pub addr: SocketAddr,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub host: Option<String>,
	pub ca: String,
	pub code: String,
}
pub(super) async fn issue(ConnectInfo(peer): ConnectInfo<Counter>) -> std::result::Result<Json<String>, Code> {
	let c = Server::load().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	if c.revoked.contains(&peer.1) {
		return Err(Code::FORBIDDEN);
	}
	make(c, None, None).map(Json).map_err(|_| Code::SERVICE_UNAVAILABLE)
}

/// Only the serialized membership writer may commit the verified invitation.
pub(crate) fn consume(code: &str) -> Result<Option<String>> {
	pending::check(code, true)
}
mod compact;
mod make;
mod symbol;
mod web;
pub(crate) use make::make;
pub(crate) use pending::visible;
pub(crate) use web::view::View;
