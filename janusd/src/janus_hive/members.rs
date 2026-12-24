// SPDX-License-Identifier: GPL-3.0-or-later
//! Carry public device pins between peers that already trust each other.
use super::{Code, Json, Remote, Result, Router};
use crate::{configuration::Server, janus_catalog::devices::Counter};
use axum::extract::ConnectInfo;
use std::net::IpAddr;
type Members = Vec<(IpAddr, String)>;
fn all(cfg: &Server) -> Members {
	cfg.clients
		.iter()
		.filter_map(|(name, ip)| {
			let pem = cfg.members.get(name).cloned().or_else(|| {
				let data = crate::janus_catalog::secret::read(&format!("{name}.pem")).ok()?;
				String::from_utf8(data).ok()
			})?;
			if !pem.starts_with("-----BEGIN CERTIFICATE-----") || pem.matches("-----BEGIN").count() != 1 {
				return None;
			}
			Some((*ip, pem))
		})
		.collect()
}
pub(super) fn share(cfg: &Server, app: Router) -> Router {
	let out = all(cfg);
	app.route(
		"/api/hive/members",
		axum::routing::get(move |ConnectInfo(c): ConnectInfo<Counter>| async move {
			if c.2 { Ok(Json(out)) } else { Err(Code::FORBIDDEN) }
		}),
	)
}
pub(super) async fn sync(peer: &Remote) -> Result<()> {
	let req = hyper::Request::get("/api/hive/members");
	let input: Members =
		serde_json::from_value(tokio::time::timeout(std::time::Duration::from_secs(5), peer.send(req, vec![])).await??)?;
	let known = all(&Server::load()?);
	for (ip, pem) in input {
		if !known.iter().any(|(_, v)| v.trim() == pem.trim()) {
			tokio::spawn(crate::janus_host::register(ip, pem)).await??;
		}
	}
	Ok(())
}
