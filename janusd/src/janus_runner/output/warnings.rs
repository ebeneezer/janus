// SPDX-License-Identifier: GPL-3.0-or-later
//! Count every omission, bounding only its serialized detail.
use super::{Output, Path};
use crate::janus_hive::CHANGE_BYTES;
use serde_json::{Value, json};
use std::os::unix::ffi::OsStrExt;

#[derive(Default)]
pub(crate) struct Warnings {
	used: usize,
	count: u64,
	items: Vec<Value>,
}
impl Warnings {
	pub fn record(&mut self, path: &Path, kind: &str) {
		self.add(path, kind, None);
	}
	pub fn add(&mut self, path: &Path, kind: &str, device: Option<(u32, u32)>) {
		self.count += 1;
		if self.used >= CHANGE_BYTES {
			return;
		}
		let name = path
			.to_str()
			.map(str::to_owned)
			.unwrap_or_else(|| path.as_os_str().as_bytes().escape_ascii().to_string());
		let mut row = json!({"kind":kind,"path":format!("/{name}")});
		if let Some((major, minor)) = device {
			row["major"] = major.into();
			row["minor"] = minor.into();
		}
		self.used += row.to_string().len() + 1;
		if self.used <= CHANGE_BYTES {
			self.items.push(row)
		}
	}
}
impl Output {
	pub fn warnings(self, bytes: u64) -> Option<Value> {
		let r = self.report;
		(r.count != 0).then(|| json!({"restore":true,"count":r.count,"planned":bytes,"items":r.items}))
	}
}
