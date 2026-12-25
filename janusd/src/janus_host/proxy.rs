// SPDX-License-Identifier: GPL-3.0-or-later
use crate::janus_hive::Hub;
use axum::{
	Json, Router,
	extract::{Path, State},
	http::StatusCode,
	routing::get,
};
use serde_json::Value;
use std::time::Duration;

pub(crate) fn client(app: Router, hub: Hub) -> Router {
	let app = super::create::compact::client(app, hub.clone());
	let handler = get(read).put(write).layer(axum::extract::DefaultBodyLimit::max(65536));
	super::create::client(super::check::client(app, hub.clone()), hub.clone())
		.merge(Router::new().route("/api/client/hosts/{name}", handler).with_state(hub))
}
type Reply = Result<Json<Value>, StatusCode>;
async fn read(State(hub): State<Hub>, Path(name): Path<String>) -> Reply {
	forward(hub, name, None).await
}
async fn write(State(hub): State<Hub>, Path(name): Path<String>, Json(data): Json<super::edit::Update>) -> Reply {
	let body = serde_json::to_vec(&data).map_err(|_| StatusCode::BAD_REQUEST)?;
	forward(hub, name, Some(body)).await
}
async fn forward(hub: Hub, name: String, data: Option<Vec<u8>>) -> Reply {
	let peer = hub.peer(&name).ok_or(StatusCode::NOT_FOUND)?;
	let req = if data.is_some() {
		hyper::Request::put("/api/host")
	} else {
		hyper::Request::get("/api/host")
	};
	let result = tokio::time::timeout(Duration::from_secs(35), peer.send(req, data.unwrap_or_default())).await;
	match result {
		Ok(Ok(data)) => Ok(Json(data)),
		_ => Err(StatusCode::BAD_GATEWAY),
	}
}
