// SPDX-License-Identifier: GPL-3.0-or-later
//! Pin entries before deciding whether it is safe to open them for reading.
use rustix::fs::{self, FileType as T, Mode, OFlags as F};
use std::{
	ffi::OsStr,
	fs::File,
	io::{Error, Result},
	os::unix::fs::MetadataExt,
};

#[cfg(any(target_os = "linux", target_os = "android"))]
pub(super) fn entry(dir: &File, n: &OsStr) -> Result<Option<File>> {
	let pin = File::from(fs::openat(dir, n, F::PATH | F::NOFOLLOW | F::CLOEXEC, Mode::empty())?);
	let kind = T::from_raw_mode(pin.metadata()?.mode());
	match kind {
		T::Socket => Ok(None),
		T::Directory => Ok(Some(File::from(fs::openat(
			&pin,
			".",
			F::DIRECTORY | F::RDONLY | F::CLOEXEC,
			Mode::empty(),
		)?))),
		T::RegularFile | T::Symlink | T::Fifo | T::BlockDevice | T::CharacterDevice => Ok(Some(pin)),
		_ => Err(Error::other("Unsupported special file.")),
	}
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(super) fn entry(dir: &File, n: &OsStr) -> Result<Option<File>> {
	let mode = fs::statat(dir, n, fs::AtFlags::SYMLINK_NOFOLLOW)?.st_mode;
	match T::from_raw_mode(mode) {
		T::Socket => return Ok(None),
		T::Directory | T::RegularFile => (),
		_ => return Err(Error::other("Unsupported special file.")),
	}
	let f = File::from(fs::openat(
		dir,
		n,
		F::RDONLY | F::CLOEXEC | F::NOFOLLOW | F::NONBLOCK,
		Mode::empty(),
	)?);
	if f.metadata()?.mode() & 0o170000 != u32::from(mode) & 0o170000 {
		return Err(Error::other("Source changed."));
	}
	Ok(Some(f))
}
