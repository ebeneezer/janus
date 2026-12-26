// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, ConnectInfo, Counter, Json, Result, Router, Server, Value, post};
use crate::{
	configuration::WebCa,
	janus_catalog::{devices, tls, transport::Remote},
	janus_host::web_ca::{current, store},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
mod authority;
mod bootstrap;
mod election;
mod policy;
#[cfg(test)]
mod tests;
mod witness;
mod wrap;

const PATH: &str = "/api/hive/web-cert";
type Reply<T> = std::result::Result<Json<T>, Code>;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
	csr: String,
}

pub(super) fn attach(app: Router) -> Router {
	let route = post(issue).get(election::status).put(witness::pin);
	app.route(PATH, route.layer(axum::extract::DefaultBodyLimit::max(8192)))
}

async fn issue(ConnectInfo(peer): ConnectInfo<Counter>, Json(body): Json<Request>) -> Reply<Value> {
	let c = client(&peer)?;
	let req = policy::parse(&body.csr).map_err(|_| Code::BAD_REQUEST)?;
	bootstrap::prepare(c).await?;
	let c = client(&peer)?;
	let Some(WebCa::Issuer { root, key, .. }) = &c.web_ca else {
		return Err(Code::CONFLICT);
	};
	let secret = wrap::secret().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let cert = authority::sign(root, key, req, &secret).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	Ok(Json(serde_json::json!({"root":root,"cert":cert})))
}

fn client(peer: &Counter) -> std::result::Result<Server, Code> {
	let c = current().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	authorize(&c, peer)?;
	Ok(c)
}

fn authorize(c: &Server, peer: &Counter) -> std::result::Result<(), Code> {
	if peer.2 || c.revoked.contains(&peer.1) {
		return Err(Code::FORBIDDEN);
	}
	let pins = devices::load(c, None).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	if !pins.values().any(|d| !d.replica && d.id == peer.1) {
		return Err(Code::FORBIDDEN);
	}
	Ok(())
}
