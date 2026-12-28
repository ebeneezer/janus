// SPDX-License-Identifier: GPL-3.0-or-later
//! Seal only a complete source stream.
use super::{
	Meter, Path, Result,
	changes::Changes,
	scan::Count,
	snapshot::{Snapshot, Stamp},
	walk,
};
use crate::janus_catalog::backup::wire::{Hashed, VERSION};
use std::io::{BufWriter, Write};
mod attrs;
mod entry;
mod files;
mod finish;
#[cfg(test)]
mod tests;

pub(super) fn write(
	paths: Vec<String>,
	mut plan: Snapshot,
	m: &Meter,
	stream: impl Write,
	modern: bool,
) -> Result<Option<serde_json::Value>> {
	let mut out = Hashed::new(BufWriter::with_capacity(131072, stream));
	let mut buf = vec![0; 131072];
	let mut actual = Count::default();
	let mut files = files::Files::default();
	files.modern = modern;
	out.write_all(VERSION.as_bytes())?;
	let mut dirs = std::mem::take(&mut plan.dirs);
	walk::walk(&paths, m, true, &mut dirs, |path, fd, s| {
		let old = plan.before(path, &mut files.report);
		let size = actual.add(s)?;
		let stamp = Stamp::new(s, size);
		let (flags, alias) = files.header(path, s, stamp)?;
		if !s.is_dir() {
			m.recent.note(path);
		}
		let unstable = if let Some(id) = alias {
			actual.bytes -= size;
			files::Files::alias(&mut out, path, s, id, m)?;
			false
		} else {
			#[cfg(any(target_os = "linux", target_os = "android"))]
			if s.is_file() {
				use std::os::fd::AsRawFd;
				*fd = std::fs::File::open(format!("/proc/self/fd/{}", fd.as_raw_fd()))?;
			}
			files.send(&mut out, fd, path, s, size, flags)?;
			entry::copy(&mut out, fd, &mut buf, m, stamp, s)?
		};
		files.report.record(path, old, Some(stamp), unstable);
		Ok(())
	})?;
	finish::seal(out, m, actual, plan, files.report)
}
