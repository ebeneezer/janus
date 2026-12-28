// SPDX-License-Identifier: GPL-3.0-or-later
//! Send data only once for stable regular-file hard links.
use super::{Changes, Meter, Path, Result, Stamp, Write, attrs::Attrs, entry};
use crate::janus_catalog::backup::wire::options::{ATTRS, FIRST, LINK};
use std::{
	collections::HashMap,
	fs::{File, Metadata},
	os::unix::fs::MetadataExt,
	sync::atomic::Ordering::Relaxed,
};
#[derive(Default)]
pub(super) struct Files {
	ids: HashMap<(u64, u64), (Stamp, u32)>,
	next: u32,
	attrs: Attrs,
	pub report: Changes,
	pub modern: bool,
}
impl Files {
	pub fn header(&mut self, path: &Path, s: &Metadata, stamp: Stamp) -> Result<(u32, Option<u32>)> {
		if !s.is_file() || s.nlink() < 2 {
			return Ok((0, None));
		}
		let key = (s.dev(), s.ino());
		if let Some(&(old, id)) = self.ids.get(&key)
			&& old == stamp
		{
			if self.modern {
				self.report.omitted(path, "hardlink")
			}
			return Ok((LINK, Some(id)));
		}
		self.ids.insert(key, (stamp, self.next));
		self.next = self.next.checked_add(1).ok_or("Too many hard links")?;
		Ok((FIRST, None))
	}
	pub fn alias(out: &mut impl Write, path: &Path, s: &Metadata, id: u32, m: &Meter) -> Result<()> {
		entry::write(out, path, s, 0, LINK)?;
		out.write_all(&id.to_be_bytes())?;
		m.files.fetch_add(1, Relaxed);
		Ok(())
	}
	pub fn send(
		&mut self,
		out: &mut impl Write,
		fd: &File,
		path: &Path,
		s: &Metadata,
		size: u64,
		mut flags: u32,
	) -> Result<()> {
		let attrs = s.is_dir() || s.is_file();
		if attrs {
			self.attrs.read(fd, path, self.modern, &mut self.report);
			if !self.attrs.data.is_empty() {
				flags |= ATTRS;
			}
		}
		entry::write(out, path, s, size, flags)?;
		if flags & ATTRS != 0 {
			out.write_all(&(self.attrs.data.len() as u32).to_be_bytes())?;
			out.write_all(&self.attrs.data)?;
		}
		Ok(())
	}
}
