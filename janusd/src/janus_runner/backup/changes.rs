// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, snapshot::Stamp};
use serde_json::{Value, json};
use std::os::unix::ffi::OsStrExt;

#[derive(Default)]
pub(super) struct Changes {
	count: u64,
	items: Vec<Value>,
	used: usize,
}
impl Changes {
	pub fn record(&mut self, path: &Path, old: Option<Stamp>, new: Option<Stamp>, unstable: bool) {
		let kind = match (old, new) {
			_ if unstable => "unstable",
			(None, Some(_)) => "added",
			(Some(_), None) => "removed",
			_ if old != new => "modified",
			_ => return,
		};
		self.detail(path, kind, old, new);
	}
	pub fn omitted(&mut self, path: &Path, kind: &str) {
		self.detail(path, kind, None, None)
	}
	fn detail(&mut self, path: &Path, kind: &str, old: Option<Stamp>, new: Option<Stamp>) {
		self.count += 1;
		if self.used >= crate::janus_hive::CHANGE_BYTES {
			return;
		}
		let name = path
			.to_str()
			.map(str::to_owned)
			.unwrap_or_else(|| path.as_os_str().as_bytes().escape_ascii().to_string());
		let mut row = json!({"kind":kind,"path":format!("/{name}")});
		if let Some(s) = old {
			row["before"] = s.bytes.into();
		}
		if let Some(s) = new {
			row["after"] = s.bytes.into();
		}
		self.used += row.to_string().len() + 1;
		if self.used <= crate::janus_hive::CHANGE_BYTES {
			self.items.push(row);
		}
	}
	pub fn finish(self, planned: u64) -> Option<Value> {
		(self.count != 0).then(|| json!({"count":self.count,"planned":planned,"items":self.items}))
	}
}
use super::snapshot::Snapshot;
impl Snapshot {
	pub fn before(&mut self, path: &Path, report: &mut Changes) -> Option<Stamp> {
		while let Some((prev, stamp)) = self.current() {
			match prev.cmp(path) {
				std::cmp::Ordering::Less => report.record(prev, Some(stamp), None, false),
				std::cmp::Ordering::Equal => {
					self.next();
					return Some(stamp);
				}
				std::cmp::Ordering::Greater => break,
			}
			self.next();
		}
		None
	}
}
