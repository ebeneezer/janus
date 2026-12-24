// SPDX-License-Identifier: GPL-3.0-or-later
//! Report detected Borg and preserve host telemetry across revisions.
use axum::{Json, Router, routing::get};
use janusd::janus_telemetry::Telemetry;
#[derive(Clone)]
pub(crate) struct Profile {
	pub stats: Telemetry,
	info: serde_json::Value,
	cpu: std::sync::Arc<dyn Fn() -> Option<f32> + Sync + Send>,
	index: crate::janus_index::Report,
}
impl Profile {
	pub fn new(stats: Telemetry, index: crate::janus_index::Report) -> Self {
		let info = serde_json::json!({"profile":"server","version":env!("CARGO_PKG_VERSION"),"host":std::fs::read_to_string("/etc/hostname").ok().map(|n|n.trim().to_owned()),"tasks":false});
		Self {
			stats,
			info,
			cpu: std::sync::Arc::new(crate::cpu::sample()),
			index,
		}
	}
	fn snapshot(&self, catalog: bool) -> serde_json::Value {
		let mut data = self.info.clone();
		data["borg_version"] = crate::configuration::borg::version().into();
		data["catalog"] = catalog.into();
		data["loglevel"] = crate::janus_log::level().into();
		data["transfers"] = self.stats.transfers();
		data["indexer"] = self.index.borrow().snapshot();
		data["cpu_percent"] = serde_json::json!((self.cpu)());
		data
	}
	pub fn attach(self, app: Router, catalog: bool) -> Router {
		let app = if catalog {
			metrics::attach(app, self.clone())
		} else {
			app
		};
		let stats = self.stats.clone();
		stats.attach(app.route("/api/server", get(move || async move { Json(self.snapshot(catalog)) })))
	}
}
mod metrics;
