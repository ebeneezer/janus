// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use axum::extract::{Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use axum::{Json, Router, routing::get};
use serde_json::{Map, json};

use super::{NAMES, Stage, Telemetry};

impl Telemetry {
	/// Keep collection requests out of the measured application traffic.
	pub fn attach(self, app: Router) -> Router {
		let stats = self.clone();
		app.layer(axum::Extension(self.clone()))
			.layer(from_fn_with_state(self, measure))
			.route(
				"/api/telemetry",
				get(move || async move {
					let stages: Map<_, _> = NAMES
						.iter()
						.zip(stats.samples.iter())
						.map(|(name, sample)| (name.to_string(), sample.snapshot()))
						.collect();
					Json(json!({
						"schema_version": 1, "profile": stats.mode,
						"uptime_ms": stats.started.elapsed().as_millis() as u64,
						"transfers":stats.transfers(),"stages": stages
					}))
				}),
			)
	}
}

async fn measure(State(stats): State<Telemetry>, req: Request, next: Next) -> Response {
	let start = Instant::now();
	if matches!(req.uri().path(), "/api/server" | "/api/telemetry/clients") {
		return next.run(req).await;
	}
	let response = next.run(req).await;
	let status = response.status();
	stats.record(
		Stage::Http,
		start.elapsed(),
		0,
		0,
		status.is_client_error() || status.is_server_error(),
	);
	response
}
