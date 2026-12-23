// SPDX-License-Identifier: GPL-3.0-or-later
//! Carry public device pins between peers that already trust each other.
use super::{Code, Json, Remote, Result, Router};
use crate::{configuration::Server, janus_catalog::devices::Counter};
use axum::extract::ConnectInfo;
use std::net::IpAddr;
type Members = Vec<(IpAddr, String)>;
pub(super) fn share(cfg: &Server, app: Router) -> Router {
	let out: Members = cfg
		.members
		.iter()
		.filter_map(|(name, pem)| Some((*cfg.clients.get(name)?, pem.clone())))
		.collect();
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
	let cfg = Server::load()?;
	for (ip, pem) in input {
		if !cfg.members.values().any(|v| v == &pem) {
			tokio::spawn(crate::janus_host::register(ip, pem)).await??;
		}
	}
	Ok(())
}
