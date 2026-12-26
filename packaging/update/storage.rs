// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::{fs::File, io::Write, path::Path};

pub(super) fn replace(target: &Path, data: &[u8]) -> Result<()> {
	let parent = target.parent().ok_or("invalid output path")?;
	let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
	tmp.write_all(data)?;
	tmp.as_file().sync_all()?;
	tmp.persist(target)?;
	File::open(parent)?.sync_all()?;
	Ok(())
}
