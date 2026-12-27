// SPDX-License-Identifier: GPL-3.0-or-later
//! Descriptor-relative directory traversal, including the configured root.
use super::Result;
use rustix::fs::{self, AtFlags, FileType, Mode, OFlags as F};
use rustix::io::Errno;
use std::os::fd::OwnedFd;
use std::path::{Component, Path};

pub fn directory(root: &OwnedFd, path: &Path) -> Result<OwnedFd> {
	let mut d = rustix::io::dup(root)?;
	let flags = F::DIRECTORY | F::CLOEXEC | F::NOFOLLOW | F::RDONLY;
	for part in path.components() {
		let Component::Normal(name) = part else {
			return Err("Invalid target component".into());
		};
		d = match fs::openat(&d, name, flags, Mode::empty()) {
			Err(Errno::NOENT) => {
				match fs::mkdirat(&d, name, Mode::RWXU) {
					Ok(()) | Err(Errno::EXIST) => (),
					Err(e) => return Err(e.into()),
				}
				fs::openat(&d, name, flags, Mode::empty())?
			}
			other => other?,
		};
	}
	Ok(d)
}
pub fn base(path: &Path) -> Result<OwnedFd> {
	let root = fs::open("/", F::RDONLY | F::DIRECTORY | F::CLOEXEC, Mode::empty())?;
	directory(&root, path.strip_prefix("/")?)
}
pub fn replaceable(d: &OwnedFd, p: &Path, pipe: bool) -> Result<()> {
	match fs::statat(d, p, AtFlags::SYMLINK_NOFOLLOW) {
		Err(Errno::NOENT) => Ok(()),
		Ok(st) if pipe && FileType::from_raw_mode(st.st_mode) == FileType::Fifo => Ok(()),
		Ok(st)
			if !pipe
				&& matches!(
					FileType::from_raw_mode(st.st_mode),
					FileType::RegularFile | FileType::Symlink
				) =>
		{
			Ok(())
		}
		_ => Err("Cannot replace this file type.".into()),
	}
}
