// SPDX-License-Identifier: GPL-3.0-or-later
//! Reuse a stable sorted listing. Every item is still pinned and checked at send time.
use super::{File, Metadata, Meter, Result};
use rustix::fs::Dir;
use std::{
	collections::HashMap,
	ffi::OsStr,
	os::unix::{ffi::OsStrExt, fs::MetadataExt},
	sync::Arc,
};
type Key = (u64, u64, i64, i64, i64, i64);
fn key(s: &Metadata) -> Key {
	(s.dev(), s.ino(), s.mtime(), s.mtime_nsec(), s.ctime(), s.ctime_nsec())
}

pub(super) enum Names {
	Raw(Vec<Vec<u8>>),
	Packed(Arc<Vec<u8>>),
}
impl Names {
	pub(super) fn visit(self, mut f: impl FnMut(&OsStr) -> Result<()>) -> Result<()> {
		match self {
			Self::Raw(v) => {
				for b in v {
					f(OsStr::from_bytes(&b))?;
				}
			}
			Self::Packed(v) => {
				for b in v.split(|b| *b == 0).filter(|b| !b.is_empty()) {
					f(OsStr::from_bytes(b))?;
				}
			}
		}
		Ok(())
	}
}
#[derive(Default)]
pub(in crate::janus_runner::backup) struct Directories {
	known: HashMap<Key, Arc<Vec<u8>>>,
	used: usize,
}
impl Directories {
	pub(super) fn names(&mut self, fd: &File, meta: &Metadata, m: &Meter, sending: bool) -> Result<Names> {
		let k = key(meta);
		if sending && let Some(names) = self.known.remove(&k) {
			return Ok(Names::Packed(names));
		}
		let mut names = Vec::new();
		let mut cost = 128;
		for row in Dir::read_from(fd)? {
			m.check()?;
			let row = row?;
			let b = row.file_name().to_bytes();
			if !matches!(b, b"." | b"..") {
				cost += b.len() + 32;
				names.push(b.to_vec());
			}
		}
		names.sort_unstable();
		if !sending && self.used + cost <= 32 << 20 && k.3 != 0 && k.5 != 0 && key(&fd.metadata()?) == k {
			let packed = Arc::new(names.join(&0u8));
			self.used += cost;
			self.known.insert(k, packed.clone());
			return Ok(Names::Packed(packed));
		}
		Ok(Names::Raw(names))
	}
}

#[cfg(test)]
mod tests;
