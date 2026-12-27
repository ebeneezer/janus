// SPDX-License-Identifier: GPL-3.0-or-later
//! Walk from / one directory at a time. Never follow a symlink.
use nix::{
	dir::{Dir, Entry, Type},
	fcntl::{AtFlags, OFlag},
	sys::stat::{Mode, SFlag, fstatat},
	unistd::{AccessFlags as A, faccessat},
};
use std::os::fd::BorrowedFd;
const NO_LINK: AtFlags = AtFlags::AT_SYMLINK_NOFOLLOW;

pub(super) fn valid(s: &str) -> bool {
	s == "/"
		|| s.len() <= 4096
			&& s.starts_with('/')
			&& !s.chars().any(char::is_control)
			&& s[1..].split('/').all(|p| !matches!(p, "" | "." | ".."))
}

pub(super) fn open(path: &str) -> nix::Result<Dir> {
	let flags = OFlag::O_CLOEXEC | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_RDONLY;
	let mut d = Dir::open("/", flags, Mode::empty())?;
	for name in path[1..].split('/').filter(|name| !name.is_empty()) {
		d = Dir::openat(&d, name, flags, Mode::empty())?;
	}
	Ok(d)
}

pub(super) fn allowed(fd: BorrowedFd<'_>, name: &str, file: bool, write: bool) -> bool {
	let mut flags = if write { A::W_OK } else { A::R_OK };
	if !file {
		flags |= A::X_OK
	}
	#[cfg(not(target_os = "android"))]
	let check = NO_LINK | AtFlags::AT_EACCESS;
	// The Android app has identical real and effective IDs. Keep link protection.
	#[cfg(target_os = "android")]
	let check = NO_LINK;
	faccessat(fd, name, flags, check).is_ok()
}
pub(super) fn file(fd: BorrowedFd<'_>, e: &Entry) -> Option<bool> {
	match e.file_type() {
		Some(Type::Directory) => Some(false),
		Some(Type::File | Type::Symlink | Type::Fifo | Type::CharacterDevice | Type::BlockDevice) => Some(true),
		Some(_) => None,
		None => {
			let m = fstatat(fd, e.file_name(), NO_LINK).ok()?.st_mode;
			match SFlag::from_bits_truncate(m) & SFlag::S_IFMT {
				SFlag::S_IFDIR => Some(false),
				SFlag::S_IFREG | SFlag::S_IFLNK | SFlag::S_IFIFO | SFlag::S_IFCHR | SFlag::S_IFBLK => Some(true),
				_ => None,
			}
		}
	}
}
