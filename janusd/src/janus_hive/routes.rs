// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Hub, Json, Remote, Result, Router, api, availability, json, mutate, options};
use crate::{
	janus_catalog::{self, tls},
	janus_runner::backup::estimate,
};

use axum::routing::{get, post, put};

pub(crate) async fn client(stats: crate::Telemetry, cfg: crate::janus_client::file::Client) -> Result<Router> {
	let hub = Hub::default();
	if !cfg.servers.is_empty() {
		let tls = if !cfg.identity.contains_key("cert.pem") {
			tls::client()?
		} else {
			tls::connect(&cfg.identity, true)?
		};
		for (name, addr) in cfg.servers {
			janusd::janus_ident::validate_name(&name)?;
			let tls = tls::for_host(&cfg.identity, &name, &tls)?;
			hub.add(name.clone(), Remote::load(&name, addr, tls, &cfg.identity));
		}
	}
	let app = super::admit::attach(Router::new())
		.route("/api/client/peers/changes", get(Hub::changes))
		.route("/api/client/peers/series", get(availability::read))
		.route("/api/client/peers/events", get(availability::events))
		.route("/api/client/backup-size/catalog", post(estimate::catalog))
		.route("/api/client/backup-size", post(estimate::read))
		.route("/api/client/metrics/{name}", get(super::metrics::events))
		.route("/api/health", get(|| async { Json(json!({"status":"ok"})) }))
		.route(
			"/api/client/paths",
			post(crate::janus_paths::read).layer(axum::extract::DefaultBodyLimit::max(16384)),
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
	let app = if cfg!(target_os = "android") {
		crate::janus_client::interval_route(app)
	} else {
		crate::janus_runner::attach(app, hub.clone(), stats)
	};
	Ok(janus_catalog::attach(app, hub))
}
