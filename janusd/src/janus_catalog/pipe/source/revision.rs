// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result};
use std::{fs, os::unix::fs::MetadataExt};
pub(super) type Revision = (u64, u64, u64, i64, i64);
/// Borg 1 selects by name. Reject any commit between the two locked commands.
pub(super) fn revision(path: &Path) -> Result<Revision> {
	let mut last = None;
	for item in fs::read_dir(path)? {
		if let Some(n) = item?
			.file_name()
			.to_str()
			.and_then(|s| s.strip_prefix("index."))
			.and_then(|s| s.parse::<u64>().ok())
		{
			last = last.max(Some(n));
		}
	}
	let n = last.ok_or("missing repository index")?;
	let m = fs::metadata(path.join(format!("index.{n}")))?;
	Ok((n, m.dev(), m.ino(), m.ctime(), m.ctime_nsec()))
}
