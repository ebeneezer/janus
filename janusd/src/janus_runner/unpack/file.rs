// SPDX-License-Identifier: GPL-3.0-or-later
//! Reuse one copy buffer for the entire stream, including large collections of tiny files.
use super::{DecInt, Metadata, Meter, Output, Read, Relaxed, Result};
use rustix::fs::{Mode, OFlags as F, openat};
use std::{fs::File, io::Write, path::Path};

pub(super) fn stage(
	o: &mut Output,
	f: &mut tar::Entry<impl Read>,
	m: &Meter,
	p: &Path,
	meta: &Metadata,
	index: usize,
) -> Result<()> {
	let flags = F::WRONLY | F::CREATE | F::EXCL | F::NOFOLLOW | F::CLOEXEC;
	let mut file = File::from(openat(&o.stage, DecInt::new(index), flags, Mode::RUSR | Mode::WUSR)?);
	let mut copied = 0;
	while copied < f.size() {
		m.check()?;
		let n = f.read(&mut o.buffer)?;
		if n == 0 {
			return Err("Truncated file".into());
		}
		file.write_all(&o.buffer[..n])?;
		copied += n as u64;
		m.bytes.fetch_add(n as u64, Relaxed);
	}
	meta.apply(&file, p, &mut o.report, o.acl)?;
	file.sync_all()?;
	Ok(())
}
