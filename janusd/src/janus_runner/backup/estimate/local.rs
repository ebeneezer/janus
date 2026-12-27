// SPDX-License-Identifier: GPL-3.0-or-later
//! Read sizes without opening file data or following links.
use super::super::{Meter, Path, Result};
use rustix::fs::{self, AtFlags, Dir, FileType as T, Mode, OFlags as F};
use std::{
	ffi::OsStr,
	os::fd::{AsFd, BorrowedFd},
	os::unix::ffi::OsStrExt,
};

#[derive(Default)]
pub(super) struct Size {
	pub bytes: u64,
	pub sockets: u64,
}
const DIR: F = F::DIRECTORY.union(F::NOFOLLOW).union(F::CLOEXEC).union(F::RDONLY);

pub(super) fn scan(paths: &[String], m: &Meter) -> Result<Size> {
	let mut size = Size::default();
	for path in paths {
		let mut parts = Path::new(path).strip_prefix("/")?.iter();
		let leaf = parts.next_back().unwrap_or(OsStr::new("."));
		let mut fd = fs::open("/", DIR, Mode::empty())?;
		for part in parts {
			fd = fs::openat(fd, part, DIR, Mode::empty())?;
		}
		size.visit(fd.as_fd(), leaf, true, m)?;
	}
	Ok(size)
}

impl Size {
	fn visit(&mut self, fd: BorrowedFd, name: &OsStr, root: bool, m: &Meter) -> Result<()> {
		m.check()?;
		let s = match fs::statat(fd, name, AtFlags::SYMLINK_NOFOLLOW) {
			Err(rustix::io::Errno::NOENT) if !root => return Ok(()),
			r => r?,
		};
		match T::from_raw_mode(s.st_mode) {
			T::RegularFile => {
				self.bytes = self
					.bytes
					.checked_add(s.st_size.try_into()?)
					.ok_or("Backup too large.")?
			}
			T::Symlink | T::Fifo | T::CharacterDevice | T::BlockDevice => (),
			T::Directory => {
				let child = match fs::openat(fd, name, DIR, Mode::empty()) {
					Err(rustix::io::Errno::NOENT) if !root => return Ok(()),
					r => r?,
				};
				let mut dir = Dir::new(child)?;
				while let Some(row) = dir.read() {
					let row = row?;
					let n = row.file_name().to_bytes();
					if !matches!(n, b"." | b"..") {
						self.visit(dir.fd()?, OsStr::from_bytes(n), false, m)?;
					}
				}
			}
			T::Socket if !root => self.sockets += 1,
			_ => return Err("Unsupported file.".into()),
		}
		Ok(())
	}
}
