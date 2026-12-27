// SPDX-License-Identifier: GPL-3.0-or-later
use super::{B64, Engine, Result, Server, Ticket, pending, secret, tls};
use std::sync::Arc;
/// Bind the first invitation to the exact settings that enabled it.
pub(crate) fn make(c: Server, initial: Option<String>, local: Option<std::net::SocketAddr>) -> Result<String> {
	if initial.is_some() != (c.clients.is_empty() && c.replicas.is_empty()) {
		return Err("membership changed".into());
	}
	let mut nonce = [0u8; 32];
	aws_lc_rs::rand::fill(&mut nonce).map_err(|_| "entropy unavailable")?;
	let code = B64.encode(nonce);
	let addr = match local {
		Some(addr) => addr,
		None => c.bind.as_ref().ok_or("bind required")?.parse()?,
	};
	if addr.port() == 0 || addr.ip().is_unspecified() || addr.ip().is_multicast() {
		return Err("invalid server address".into());
	}
	let ticket = Ticket {
		code: code.clone(),
		server: c.name.clone(),
		addr,
		host: super::super::directory::contact::local(addr),
		ca: String::from_utf8(secret::read("ca.pem")?)?,
	};
	let key = B64.encode(serde_json::to_vec(&ticket)?);
	let tls = tls::server(&c.members, true)?;
	let initial = initial.map(|raw| {
		let qr = super::compact::pack(&ticket).unwrap_or_else(|| key.as_bytes().to_vec());
		(raw, Arc::new(super::View::new(qr)))
	});
	crate::janus_host::publish_invitation(&c, || pending::set(code, tls, initial))?;
	Ok(key)
}
