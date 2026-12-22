// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, Hub, Remote, Result, Router, api, mutate, options};
use crate::janus_catalog::{self, tls};
use axum::{
	Json,
	routing::{get, put},
};
use std::{collections::BTreeMap, env};

pub(crate) async fn client(stats: janusd::janus_telemetry::Telemetry) -> Result<Router> {
	let mut links = BTreeMap::new();
	let mut primary = String::new();
	if let Ok(list) = env::var("JANUSD_PEERS") {
		let tls = tls::client()?;
		for pair in list.split(',') {
			let (name, addr) = pair.split_once('=').ok_or("invalid server binding")?;
			janusd::janus_ident::validate_name(name)?;
			if primary.is_empty() {
				primary = name.to_owned()
			}
			links.insert(
				name.to_string(),
				Remote {
					address: addr.parse()?,
					tls: tls.clone(),
				},
			);
		}
	}
	let hub = Hub {
		first: Default::default(),
		links: Arc::new(links),
		primary,
	};
	if !hub.links.is_empty() {
		match options::load(&hub).await {
			Ok(row) => *hub.first.lock().unwrap() = Some((std::time::Instant::now(), row.map(|v| v.layout))),
			Err(_) => tracing::warn!("profile unavailable, retry on connection"),
		}
	}
	let app = Router::new()
		.route(
			"/api/health",
			get(|| async { Json(serde_json::json!({"status":"ok"})) }),
		)
		.route(
			"/api/client/paths",
			axum::routing::post(crate::janus_paths::read).layer(axum::extract::DefaultBodyLimit::max(16384)),
		)
		.route("/api/client/workspace", get(options::workspace))
		.route("/api/cfg/janus-workspace", put(options::save))
		.route("/api/client/draft", get(options::draft).put(options::persist))
		.route("/api/client/definitions", get(api::list))
		.route(
			"/api/client/definitions/{id}",
			get(api::one)
				.put(mutate::save)
				.patch(mutate::toggle)
				.delete(mutate::remove),
		)
		.with_state(hub.clone());
	let app = crate::janus_runner::attach(app, hub.clone(), stats);
	Ok(janus_catalog::attach(app, hub))
}
