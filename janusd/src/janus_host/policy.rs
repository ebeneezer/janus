// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Policy {
	pub compression: String,
	pub level: u8,
	pub auto: bool,
	pub parallel: u8,
	pub lock_seconds: u32,
	pub idle_seconds: u32,
	// Consume the retired key in old TOML and client requests without storing its value.
	#[serde(rename = "quota_gb", skip_serializing)]
	obsolete: serde::de::IgnoredAny,
	pub purge_days: u32,
	pub completed_task_days: u32,
	pub prune_days: u32,
	pub prune_interval_days: u32,
	pub compact_days: u32,
}
impl Default for Policy {
	fn default() -> Self {
		Self {
			compression: "lz4".into(),
			level: 3,
			auto: false,
			parallel: 4,
			lock_seconds: 30,
			idle_seconds: 120,
			obsolete: serde::de::IgnoredAny,
			purge_days: 30,
			completed_task_days: 0,
			prune_days: 0,
			prune_interval_days: 0,
			compact_days: 0,
		}
	}
}
impl Policy {
	pub fn valid(&self) -> bool {
		let levels = match self.compression.as_str() {
			"lz4" | "none" => !self.auto,
			"zstd" => (1..=22).contains(&self.level),
			"zlib" => self.level <= 9,
			"lzma" => self.level <= 6,
			_ => false,
		};
		levels
			&& (1..=32).contains(&self.parallel)
			&& self.lock_seconds <= 600
			&& (10..=3600).contains(&self.idle_seconds)
			&& self.purge_days <= 3650
			&& self.completed_task_days <= 3650
			&& self.prune_days <= 3650
			&& self.prune_interval_days <= 3650
			&& self.compact_days <= 3650
	}
	pub fn spec(&self) -> String {
		let mut spec = self.compression.clone();
		if !matches!(spec.as_str(), "lz4" | "none") {
			spec.push_str(&format!(",{}", self.level));
		}
		if self.auto { format!("auto,{spec}") } else { spec }
	}
}
