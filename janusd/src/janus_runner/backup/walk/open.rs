// SPDX-License-Identifier: GPL-3.0-or-later
//! Do not follow a symlink substituted during the walk.
use rustix::fs::{self, AtFlags, FileType, Mode, OFlags as F};
use std::{
	ffi::OsStr,
	fs::File,
	io::{Error, Result},
};
const FLAGS: F = F::RDONLY.union(F::CLOEXEC).union(F::NOFOLLOW).union(F::NONBLOCK);
pub(super) fn entry(dir: &File, n: &OsStr) -> Result<File> {
	let s = fs::statat(dir, n, AtFlags::SYMLINK_NOFOLLOW)?;
	let ty = FileType::from_raw_mode(s.st_mode);
	#[cfg(target_os = "linux")]
	if ty == FileType::Symlink {
		let f = File::from(fs::openat(dir, n, F::PATH | F::CLOEXEC | F::NOFOLLOW, Mode::empty())?);
		if !f.metadata()?.is_symlink() {
			return Err(Error::other("Source changed."));
		}
		return Ok(f);
	}
	if !matches!(ty, FileType::Directory | FileType::RegularFile) {
		return Err(Error::other("Unsupported special file."));
	}
	let file = File::from(fs::openat(dir, n, FLAGS, Mode::empty())?);
	let meta = file.metadata()?;
	if !(meta.is_dir() || meta.is_file()) {
		return Err(Error::other("Source changed."));
	}
	Ok(file)
}
