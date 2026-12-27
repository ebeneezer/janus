// SPDX-License-Identifier: GPL-3.0-or-later
//! Transfer complete entries and seal the observed totals at EOF.
use super::{
	Meter, Path, Result,
	changes::Changes,
	scan::Count,
	snapshot::{Snapshot, Stamp},
	walk,
};
use crate::janus_catalog::backup::wire::{Hashed, VERSION};
use std::io::{BufWriter, Write};
mod entry;
#[cfg(test)]
mod tests;

pub(super) fn write(
	paths: Vec<String>,
	mut plan: Snapshot,
	m: &Meter,
	stream: impl Write,
) -> Result<Option<serde_json::Value>> {
	let mut out = Hashed::new(BufWriter::with_capacity(131072, stream));
	let mut buf = vec![0; 131072];
	let mut actual = Count::default();
	let mut report = Changes::default();
	out.write_all(VERSION.as_bytes())?;
	walk::walk(&paths, m, true, |path, fd| {
		let old = plan.before(path, &mut report);
		let s = fd.metadata()?;
		let size = actual.add(&s)?;
		let stamp = Stamp::new(&s, size);
		entry::write(&mut out, path, &s, size)?;
		#[cfg(any(target_os = "linux", target_os = "android"))]
		if s.is_file() && size > 0 {
			use std::os::fd::AsRawFd;
			*fd = std::fs::File::open(format!("/proc/self/fd/{}", fd.as_raw_fd()))?;
		}
		let unstable = entry::copy(&mut out, fd, &mut buf, m, stamp, &s)?;
		report.record(path, old, Some(stamp), unstable);
		Ok(())
	})?;
	while let Some((path, old)) = plan.current() {
		m.check()?;
		report.record(path, Some(old), None, false);
		plan.next();
	}
	m.check()?;
	if actual.items == 0 {
		return Err("All backup sources disappeared.".into());
	}
	out.write_all(&0u32.to_be_bytes())?;
	let (mut out, digest) = out.finish();
	out.write_all(&actual.items.to_be_bytes())?;
	out.write_all(&actual.bytes.to_be_bytes())?;
	out.write_all(&digest)?;
	out.write_all(b"DONE")?;
	out.flush()?;
	m.sent(actual.bytes);
	Ok(report.finish(plan.count.bytes))
}
