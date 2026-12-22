// SPDX-License-Identifier: GPL-3.0-or-later

//! Runtime services selected by one binary.

use std::{env, path::Path, process::Stdio, time::Duration};

use axum::{Json, Router, routing::get};
use janusd::janus_telemetry::{Stage, Telemetry};
use janusd::{janus_borg::series_from_version_string, janus_http::web::with_web_root};
use tokio::{process::Command, time::timeout};

/// Register only the HTTP services used by this host.
pub(crate) async fn configure(app: Router, client: bool) -> Result<Router, super::BoxError> {
	let stats = Telemetry::new(client);
	if client {
		let root = env::var_os("JANUSD_WEB_ROOT").unwrap_or_else(|| "/var/www/janus".into());
		tracing::info!("starting client");
		return Ok(stats.attach(with_web_root(app, Path::new(&root))?));
	}
	let started = std::time::Instant::now();
	let version = borg_version().await;
	stats.record(Stage::BorgProbe, started.elapsed(), 0, 0, version.is_none());
	let info = Json(serde_json::json!({
		"profile": "server",
		"version": env!("CARGO_PKG_VERSION"),
		"host": env::var("JANUSD_HOST").ok(),
		"borg_version": version,
		"catalog": false,
		"tasks": false
	}));
	tracing::info!("starting server");
	Ok(stats.attach(app.route("/api/server", get(move || async move { info }))))
}

/// Probe once at startup. Keep configuration available if Borg is missing.
async fn borg_version() -> Option<String> {
	let mut cmd = Command::new("borg");
	cmd.arg("--version").kill_on_drop(true).stdin(Stdio::null());
	let output = timeout(Duration::from_secs(5), cmd.output()).await.ok()?.ok()?;
	if !output.status.success() {
		return None;
	}
	let line = std::str::from_utf8(&output.stdout).ok()?.lines().next()?;
	if series_from_version_string(line).is_none() {
		tracing::warn!("unrecognized Borg series");
	}
	Some(line.into())
}
