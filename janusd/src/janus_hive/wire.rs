// SPDX-License-Identifier: GPL-3.0-or-later
use super::Value;
use crate::janus_definition::Definition;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layout {
	pub schema_version: u8,
	pub theme: String,
	pub left: u16,
	pub mid: u16,
}
impl Layout {
	pub fn valid(&self) -> bool {
		self.schema_version == 1
			&& matches!(self.theme.as_str(), "auto" | "dark" | "light")
			&& (205..=405).contains(&self.left)
			&& (300..=540).contains(&self.mid)
	}
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub(super) struct Row {
	pub device: String,
	pub revision: i64,
	pub issuer: String,
	pub layout: Layout,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Call {
	Run {
		id: String,
		revision: i64,
		before: Value,
		after: Value,
	},
	Preferences,
	Update {
		layout: Layout,
		base: i64,
	},
	Replicate {
		after: String,
	},
	Draft,
	StoreDraft {
		body: Value,
	},
	Definitions {
		after: String,
	},
	Open {
		id: String,
	},
	Save {
		id: String,
		task: Definition,
		#[serde(default, skip_serializing_if = "std::ops::Not::not")]
		activate: bool,
		revision: Option<i64>,
	},
	Toggle {
		id: String,
		revision: i64,
		disabled: bool,
	},
	Remove {
		id: String,
		revision: Option<i64>,
	},
}
pub(super) fn valid_id(id: &str) -> bool {
	id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit())
}
