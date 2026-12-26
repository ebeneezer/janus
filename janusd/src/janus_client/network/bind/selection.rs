// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{file, view};
use super::{Listener, SocketAddr, one};
use std::io::Result;
use tokio::net::TcpSocket;

pub(in super::super) fn listeners(addr: Option<SocketAddr>, cfg: &file::Client, fixed: bool) -> Result<Vec<Listener>> {
	match addr {
		Some(a) if cfg.tailscale => Ok(vec![one(a, Some("tailscale0"))?, one(a, Some("lo"))?]),
		Some(a) if fixed || cfg.web_interfaces.is_none() => Ok(vec![one(a, None)?]),
		_ => devices(
			addr.map_or(8420, |a| a.port()),
			cfg.web_interfaces.as_deref().unwrap_or_default(),
		),
	}
}
pub(in super::super) fn devices(port: u16, names: &[String]) -> Result<Vec<Listener>> {
	let mut addr = SocketAddr::from(([0; 8], port));
	if TcpSocket::new_v6().is_err() {
		addr = SocketAddr::from(([0; 4], port));
	}
	if names.is_empty() {
		let mut sockets = vec![one(addr, None)?];
		if view::names().map_err(std::io::Error::other)?.contains("tailscale0") {
			sockets.push(one(addr, Some("tailscale0"))?);
		}
		return Ok(sockets);
	}
	let mut sockets = names.iter().map(|n| one(addr, Some(n))).collect::<Result<Vec<_>>>()?;
	// LAN traffic cannot carry the cookie. Keep a local SSH endpoint for these selections.
	if !names.iter().any(|n| n == "lo" || n == "tailscale0") {
		sockets.push(one(SocketAddr::from(([127, 0, 0, 1], port)), None)?);
	}
	Ok(sockets)
}
