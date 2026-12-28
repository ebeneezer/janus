// SPDX-License-Identifier: GPL-3.0-or-later
//! Server-only reconciliation. All SQL stays on the server.
mod events;
pub(crate) use events::changed;
mod bulk;
mod encode;
pub(crate) mod erase;
mod ingest;
mod portable;
#[cfg(test)]
pub(crate) use portable::fixture::fixture;
mod publish;
mod reason;
mod reconcile;
mod source;
mod status;
mod store;
mod watch;
static WRITER: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub(crate) static RECHECK: tokio::sync::Notify = tokio::sync::Notify::const_new();
use janusd::janus_telemetry::{Stage, Telemetry};
use serde_json::{Value, json};
use source::Source;
use std::path::Path;
use tokio_postgres::Client;
type Result<T> = std::result::Result<T, crate::BoxError>;
mod control;
pub(crate) use control::{Control, Report};

#[derive(serde::Deserialize, PartialEq)]
struct Inventory(String, String, Vec<String>);

#[derive(serde::Deserialize, serde::Serialize, Clone, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Settings {
	pub enabled: bool,
	pub interval_seconds: u64,
}
impl Default for Settings {
	fn default() -> Self {
		Self {
			enabled: false,
			interval_seconds: 900,
		}
	}
}
#[async_trait::async_trait]
trait CatalogStore: Sync {
	async fn reconcile(&self, name: &str, path: &Path, stats: &Telemetry) -> Result<Value>;
}
struct Postgres<'a>(&'a crate::configuration::Database);
fn clock() -> std::time::Instant {
	std::time::Instant::now()
}

#[test]
fn index_period_default_and_override() {
	for (source, expected) in [("", 900), ("enabled = true", 900), ("interval_seconds = 60", 60)] {
		let cfg: Settings = toml::from_str(source).unwrap();
		assert_eq!(cfg.interval_seconds, expected);
	}
}
