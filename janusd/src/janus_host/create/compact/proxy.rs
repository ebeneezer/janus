// SPDX-License-Identifier: GPL-3.0-or-later
use crate::janus_hive::Hub;
use axum::{
	Json, Router,
	extract::{Path, State},
	http::StatusCode as Code,
	routing::get,
};
use serde_json::Value;
type Reply = Result<Json<Value>, Code>;

pub(in crate::janus_host) fn client(app: Router, hub: Hub) -> Router {
	app.merge(
		Router::new()
			.route("/api/client/hosts/{name}/maintenance", get(read).post(start))
			.with_state(hub),
	)
}
async fn read(State(h): State<Hub>, Path(name): Path<String>) -> Reply {
	forward(h, name, None).await
}
async fn start(State(h): State<Hub>, Path(name): Path<String>, Json(v): Json<Value>) -> Reply {
	forward(h, name, Some(v)).await
}
async fn forward(h: Hub, name: String, data: Option<Value>) -> Reply {
	let p = h.peer(&name).ok_or(Code::NOT_FOUND)?;
	let path = "/api/host/maintenance";
	let r = if data.is_some() {
		hyper::Request::post(path)
	} else {
		hyper::Request::get(path)
	};
	let body = data.map(|v| v.to_string().into_bytes()).unwrap_or_default();
	tokio::time::timeout(std::time::Duration::from_secs(9), p.send(r, body))
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map(Json)
		.map_err(|_| Code::BAD_GATEWAY)
}
