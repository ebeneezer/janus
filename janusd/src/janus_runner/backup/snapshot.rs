// SPDX-License-Identifier: GPL-3.0-or-later
//! Ordered, prefix-compressed scan. Retain path bytes, never file contents.
use super::{Meter, Path, Result, scan::Count, walk};
use std::{collections::VecDeque, ffi::OsStr, os::unix::ffi::OsStrExt};
mod stamp;
pub(super) use stamp::Stamp;

struct Entry {
	keep: u16,
	len: u16,
	stamp: Stamp,
}
#[derive(Default)]
pub(super) struct Snapshot {
	pub count: Count,
	pub dirs: walk::Directories,
	entries: VecDeque<Entry>,
	suffixes: Vec<u8>,
	position: usize,
	name: Vec<u8>,
}
impl Snapshot {
	pub fn scan(paths: &[String], m: &Meter) -> Result<Self> {
		let mut s = Self::default();
		let mut dirs = walk::Directories::default();
		walk::walk(paths, m, false, &mut dirs, |path, _, meta| {
			let raw = path.as_os_str().as_bytes();
			let stamp = Stamp::new(meta, s.count.add(meta)?);
			let n = s.name.iter().zip(raw).take_while(|(a, b)| a == b).count();
			let tail = &raw[n..];
			s.entries.try_reserve(1)?;
			s.suffixes.try_reserve(tail.len())?;
			s.entries.push_back(Entry {
				keep: n.try_into()?,
				len: tail.len().try_into()?,
				stamp,
			});
			s.suffixes.extend_from_slice(tail);
			s.name.truncate(n);
			s.name.extend_from_slice(tail);
			Ok(())
		})?;
		if s.entries.is_empty() {
			return Err("Empty backup.".into());
		}
		s.dirs = dirs;
		s.name.clear();
		s.advance();
		Ok(s)
	}
	pub fn current(&self) -> Option<(&Path, Stamp)> {
		let first = self.entries.front()?;
		Some((Path::new(OsStr::from_bytes(&self.name)), first.stamp))
	}
	pub fn next(&mut self) {
		self.entries.pop_front();
		self.advance();
	}
	fn advance(&mut self) {
		if let Some(row) = self.entries.front() {
			let end = self.position + usize::from(row.len);
			self.name.truncate(usize::from(row.keep));
			self.name.extend_from_slice(&self.suffixes[self.position..end]);
			self.position = end;
		}
	}
}
