// SPDX-License-Identifier: GPL-3.0-or-later
//! Reuse a stable sorted listing. Every item is still pinned and checked at send time.
use super::{File, Metadata, Meter, Result};
use rustix::fs::Dir;
use std::{
	collections::HashMap,
	ffi::OsString,
	os::unix::{ffi::OsStringExt, fs::MetadataExt},
};
type Key = (u64, u64, i64, i64, i64, i64);
fn key(s: &Metadata) -> Key {
	(s.dev(), s.ino(), s.mtime(), s.mtime_nsec(), s.ctime(), s.ctime_nsec())
}
#[derive(Default)]
pub(in crate::janus_runner::backup) struct Directories {
	known: HashMap<Key, std::sync::Arc<Vec<OsString>>>,
	used: usize,
}
impl Directories {
	pub(super) fn names(
		&mut self,
		fd: &File,
		meta: &Metadata,
		m: &Meter,
		sending: bool,
	) -> Result<std::sync::Arc<Vec<OsString>>> {
		let k = key(meta);
		if sending && let Some(names) = self.known.remove(&k) {
			return Ok(names);
		}
		let mut names = Vec::new();
		let mut cost = 128;
		for row in Dir::read_from(fd)? {
			m.check()?;
			let row = row?;
			let b = row.file_name().to_bytes();
			if !matches!(b, b"." | b"..") {
				cost += b.len() + 32;
				names.push(OsString::from_vec(b.to_vec()));
			}
		}
		names.sort_unstable();
		let names = std::sync::Arc::new(names);
		if !sending && self.used + cost <= 32 << 20 && k.3 != 0 && k.5 != 0 && key(&fd.metadata()?) == k {
			self.used += cost;
			self.known.insert(k, names.clone());
		}
		Ok(names)
	}
}
