// SPDX-License-Identifier: GPL-3.0-or-later
//! Descriptor-relative directory traversal, including the configured root.
use super::Result;
use rustix::fs::{self, Mode, OFlags as F};
use rustix::io::Errno;
use std::{
	os::fd::OwnedFd,
	path::{Component, Path},
};

pub fn directory(root: &OwnedFd, path: &Path, create: bool) -> Result<(OwnedFd, bool)> {
	let mut d = rustix::io::dup(root)?;
	let flags = F::DIRECTORY | F::CLOEXEC | F::NOFOLLOW | F::RDONLY;
	let mut created = false;
	for part in path.components() {
		let Component::Normal(name) = part else {
			return Err("Invalid target component".into());
		};
		created = false;
		d = match fs::openat(&d, name, flags, Mode::empty()) {
			Err(Errno::NOENT) if create => {
				match fs::mkdirat(&d, name, Mode::RWXU) {
					Ok(()) => created = true,
					Err(Errno::EXIST) => (),
					Err(e) => return Err(e.into()),
				}
				fs::openat(&d, name, flags, Mode::empty())?
			}
			other => other?,
		};
	}
	Ok((d, created))
}
pub fn base(path: &Path) -> Result<OwnedFd> {
	let root = fs::open("/", F::RDONLY | F::DIRECTORY | F::CLOEXEC, Mode::empty())?;
	Ok(directory(&root, path.strip_prefix("/")?, true)?.0)
}
