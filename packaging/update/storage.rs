// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, version::LIMIT};
use nix::libc::{O_NOFOLLOW, O_NONBLOCK};
use std::{
	fs::{self, File},
	io::{Read, Write},
	os::unix::fs::OpenOptionsExt,
	path::{Path, PathBuf},
};

pub(super) fn read(path: &Path) -> Result<Vec<u8>> {
	let f = File::options()
		.read(true)
		.custom_flags(O_NOFOLLOW | O_NONBLOCK)
		.open(path)?;
	let m = f.metadata()?;
	if !m.is_file() || m.len() > LIMIT as u64 {
		return Err("invalid package file".into());
	}
	let mut data = Vec::with_capacity(m.len() as usize);
	f.take(LIMIT as u64 + 1).read_to_end(&mut data)?;
	if data.len() > LIMIT {
		return Err("oversized package".into());
	}
	Ok(data)
}
pub(super) fn replace(target: &Path, data: &[u8]) -> Result<()> {
	let parent = target.parent().ok_or("invalid output path")?;
	let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
	tmp.write_all(data)?;
	tmp.as_file().sync_all()?;
	tmp.persist(target)?;
	File::open(parent)?.sync_all()?;
	Ok(())
}
pub(super) fn inbox(state: &Path) -> Result<Vec<PathBuf>> {
	let dir = state.join("inbox");
	if !dir.try_exists()? {
		return Ok(vec![]);
	}
	let mut sources = Vec::new();
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		let path = entry.path();
		if path.extension().is_some_and(|ext| ext == "janus") && entry.file_type()?.is_file() {
			sources.push(path);
		}
	}
	Ok(sources)
}
