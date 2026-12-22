// SPDX-License-Identifier: GPL-3.0-or-later
use super::Request;
use crate::janus_hive::Hub;
use axum::{Json, Router, extract::State, routing::post};
use janusd::janus_http::ApiError;
use std::time::Duration;
use tokio::time::timeout;

pub(crate) fn attach(app: Router, hub: Hub) -> Router {
	let app = crate::janus_host::client(app, hub.clone());
	let names: Vec<_> = hub.links.keys().cloned().collect();
	app.route(
		"/api/client/peers",
		axum::routing::get(move || async move { Json(names) }),
	)
	.merge(Router::new().route("/api/catalog/read", post(read)).with_state(hub))
}
async fn read(
	axum::Extension(stats): axum::Extension<janusd::janus_telemetry::Telemetry>,
	State(hub): State<Hub>,
	Json(q): Json<Request>,
) -> std::result::Result<axum::response::Response, ApiError> {
	if !q.valid() {
		return Err(ApiError::bad_request("Invalid catalog request."));
	}
	let peer = hub
		.links
		.get(&q.server)
		.ok_or_else(|| ApiError::not_found("Unknown server."))?;
	let (req, body) = match q.view {
		super::View::Status => (hyper::Request::get("/api/server"), vec![]),
		super::View::Clients => (hyper::Request::get("/api/telemetry/clients"), vec![]),
		_ => (
			hyper::Request::post("/api/catalog/read"),
			serde_json::to_vec(&q).map_err(|_| ApiError::bad_request("Invalid request."))?,
		),
	};
	match timeout(Duration::from_secs(60), peer.send(req, body)).await {
		Ok(Ok(data)) => Ok(super::page::response(data, stats)),
		_ => Err(ApiError::internal(
			"Catalog unavailable. Retry or reopen the repository.",
		)),
	}
}
