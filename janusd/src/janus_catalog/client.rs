// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Request, Result, tls, transport::Remote};
use axum::{Json, Router, extract::State, routing::post};
use janusd::janus_http::ApiError;
use std::{collections::HashMap, env, time::Duration};
use tokio::time::timeout;

type Links = std::sync::Arc<HashMap<String, Remote>>;

pub(crate) fn attach(app: Router) -> Result<Router> {
	let mut links: HashMap<String, Remote> = HashMap::new();
	if let Ok(list) = env::var("JANUSD_PEERS") {
		let tls = tls::client()?;
		for entry in list.split(',') {
			let (name, target) = entry.split_once('=').ok_or("invalid server binding")?;
			links.insert(
				name.into(),
				Remote {
					address: target.parse()?,
					tls: tls.clone(),
				},
			);
		}
	}
	let mut names: Vec<_> = links.keys().cloned().collect();
	names.sort();
	Ok(app
		.route(
			"/api/client/peers",
			axum::routing::get(move || async move { Json(names) }),
		)
		.merge(
			Router::new()
				.route("/api/catalog/read", post(read))
				.with_state(std::sync::Arc::new(links)),
		))
}

async fn read(
	axum::Extension(stats): axum::Extension<janusd::janus_telemetry::Telemetry>,
	State(links): State<Links>,
	Json(q): Json<Request>,
) -> std::result::Result<axum::response::Response, ApiError> {
	if !q.valid() {
		return Err(ApiError::bad_request("Invalid catalog request."));
	}

	let peer = links
		.get(&q.server)
		.ok_or_else(|| ApiError::not_found("No catalog connection configured for this host."))?;
	match timeout(Duration::from_secs(60), peer.fetch(&q)).await {
		Ok(Ok(data)) => Ok(super::page::response(data, stats)),
		_ => Err(ApiError::internal(
			"Catalog unavailable. Retry or reopen the repository.",
		)),
	}
}
