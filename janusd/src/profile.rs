// SPDX-License-Identifier: GPL-3.0-or-later
//! Probe Borg once and preserve host telemetry across revisions.
use axum::{Json, Router, routing::get};
use janusd::{
	janus_borg::series_from_version_string,
	janus_telemetry::{Stage, Telemetry},
};
use std::{process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};
#[derive(Clone)]
pub(crate) struct Profile {
	pub stats: Telemetry,
	info: serde_json::Value,
	cpu: std::sync::Arc<dyn Fn() -> Option<f32> + Sync + Send>,
	index: crate::janus_index::Report,
}
impl Profile {
	pub async fn new(stats: Telemetry, index: crate::janus_index::Report) -> Self {
		let started = std::time::Instant::now();
		let version = borg_version().await;
		stats.record(Stage::BorgProbe, started.elapsed(), 0, 0, version.is_none());
		let info = serde_json::json!({"profile":"server","version":env!("CARGO_PKG_VERSION"),"host":std::fs::read_to_string("/etc/hostname").ok().map(|n|n.trim().to_owned()),"borg_version":version,"tasks":false});
		Self {
			stats,
			info,
			cpu: std::sync::Arc::new(crate::cpu::sample()),
			index,
		}
	}
	pub fn attach(self, app: Router, catalog: bool) -> Router {
		let active = self.stats.clone();
		self.stats.attach(app.route(
			"/api/server",
			get(move || async move {
				let mut data = self.info;
				data["catalog"] = catalog.into();
				data["loglevel"] = crate::janus_log::level().into();
				data["transfers"] = active.transfers();
				data["indexer"] = self.index.borrow().snapshot();
				data["cpu_percent"] = serde_json::json!((self.cpu)());
				Json(data)
			}),
		))
	}
}
async fn borg_version() -> Option<String> {
	let mut cmd = Command::new("borg");
	cmd.arg("--version").kill_on_drop(true).stdin(Stdio::null());
	let out = timeout(Duration::from_secs(5), cmd.output()).await.ok()?.ok()?;
	if !out.status.success() {
		return None;
	}
	let line = std::str::from_utf8(&out.stdout).ok()?.lines().next()?;
	series_from_version_string(line)?;
	Some(line.into())
}
