// SPDX-License-Identifier: GPL-3.0-or-later
use super::{ACTIVE, Counter, Reply};
use crate::janus_hive::Hub;
use axum::{
	Json, Router,
	extract::{ConnectInfo, Path, State},
	http::StatusCode as Code,
	routing::post,
};
use serde_json::json;
pub(super) fn server(app: Router) -> Router {
	app.route("/api/host/check", post(check))
}
async fn check(ConnectInfo(c): ConnectInfo<Counter>, Json(_): Json<serde_json::Value>) -> Reply {
	if c.2 {
		return Err(Code::FORBIDDEN);
	}
	if !ACTIVE.borrow().as_ref().is_some_and(|s| s.indexer.enabled) {
		return Err(Code::CONFLICT);
	}
	crate::janus_index::RECHECK.notify_one();
	Ok(Json(json!({"queued":true})))
}
pub(super) fn client(app: Router, hub: Hub) -> Router {
	app.merge(
		Router::new()
			.route("/api/client/hosts/{name}/check", post(forward))
			.with_state(hub),
	)
}
async fn forward(State(hub): State<Hub>, Path(name): Path<String>, Json(_): Json<serde_json::Value>) -> Reply {
	let peer = hub.links.get(&name).ok_or(Code::NOT_FOUND)?;
	let req = hyper::Request::post("/api/host/check");
	tokio::time::timeout(std::time::Duration::from_secs(9), peer.send(req, b"{}".to_vec()))
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map(Json)
		.map_err(|_| Code::BAD_GATEWAY)
}
