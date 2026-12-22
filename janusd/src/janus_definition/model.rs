// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
	pub schema_version: u8,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub disabled: bool,
	pub server: String,
	pub start_ms: Option<u64>,
	pub interval_minutes: Option<u32>,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub calendar: Option<super::calendar::Calendar>,
	pub action: Action,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Action {
	Restore { target: String, items: Vec<Item> },
	Backup { repo: String, paths: Vec<String> },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Item {
	pub repo: String,
	pub generation: String,
	pub origin: i32,
	pub file: Option<i32>,
	pub path: String,
	pub folder: bool,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub bytes: Option<u64>,
	pub version: Option<Version>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Version {
	pub archive: String,
	pub ordinal: u64,
	pub started: String,
}

pub(super) fn bad_label(s: &str) -> bool {
	s.trim().is_empty() || s.chars().count() > 100 || s.chars().any(char::is_control)
}
