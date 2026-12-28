// SPDX-License-Identifier: GPL-3.0-or-later
//! Ordered, prefix-compressed scan. Retain path bytes, never file contents.
use super::{Meter, Path, Result, scan::Count, walk};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
mod blocks;
mod stamp;
pub(super) use stamp::Stamp;

#[derive(Default)]
pub(super) struct Snapshot {
	pub count: Count,
	pub dirs: walk::Directories,
	rows: blocks::Rows,
	name: Vec<u8>,
	stamp: Option<Stamp>,
}
impl Snapshot {
	/// Capture a full scan and prime the first entry for comparison.
	pub fn scan(paths: &[String], m: &Meter) -> Result<Self> {
		let mut s = Self::default();
		let mut dirs = walk::Directories::default();
		walk::walk(paths, m, false, &mut dirs, |path, _, meta| {
			let raw = path.as_os_str().as_bytes();
			let stamp = Stamp::new(meta, s.count.add(meta)?);
			let n = s.name.iter().zip(raw).take_while(|(a, b)| a == b).count();
			let tail = &raw[n..];
			s.rows.push(n.try_into()?, tail, stamp)?;
			s.name.truncate(n);
			s.name.try_reserve(tail.len())?;
			s.name.extend_from_slice(tail);
			Ok(())
		})?;
		if s.count.items == 0 {
			return Err("Empty backup.".into());
		}
		s.dirs = dirs;
		s.name.clear();
		s.next();
		Ok(s)
	}
	/// Borrow the reconstructed path without consuming it.
	pub fn current(&self) -> Option<(&Path, Stamp)> {
		Some((Path::new(OsStr::from_bytes(&self.name)), self.stamp?))
	}
	/// Consume the current entry and reconstruct the next path in place.
	pub fn next(&mut self) {
		self.stamp = self.rows.pop(&mut self.name);
	}
}
