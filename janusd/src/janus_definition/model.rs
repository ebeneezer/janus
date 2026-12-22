// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Definition {
	pub schema_version: u8,
	pub server: String,
	pub start_ms: Option<u64>,
	pub interval_minutes: Option<u32>,
	pub action: Action,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Action {
	Restore { target: String, items: Vec<Item> },
	Backup { repo: String, paths: Vec<String> },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Item {
	pub repo: String,
	pub generation: String,
	pub origin: i32,
	pub file: Option<i32>,
	pub path: String,
	pub folder: bool,
	pub version: Option<Version>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Version {
	pub archive: String,
	pub ordinal: u64,
	pub started: String,
}

impl Definition {
	pub fn header(&self, id: &str) -> serde_json::Value {
		let (kind, n) = match &self.action {
			Action::Backup { paths, .. } => ("backup", paths.len()),
			Action::Restore { items, .. } => ("restore", items.len()),
		};
		serde_json::json!({"id":id,"server":self.server,"kind":kind,"count":n,
    "start_ms":self.start_ms,"interval_minutes":self.interval_minutes})
	}
}
