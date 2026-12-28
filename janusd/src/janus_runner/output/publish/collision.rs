// SPDX-License-Identifier: GPL-3.0-or-later
//! Devices never replace any existing path. Check both before and during publication.
use super::{Leaf, Path, Result};
use rustix::{
	fs::{self, AtFlags, FileType as T, RenameFlags},
	io::Errno,
	path::DecInt,
};
use std::os::fd::OwnedFd;

impl Leaf {
	pub(super) fn publish(&self, stage: &OwnedFd, dir: &OwnedFd, name: &Path, commit: bool) -> Result<()> {
		let index = match *self {
			Self::File(i, _) | Self::Other(i, _) | Self::Device(i) => i,
			Self::Skipped => return Ok(()),
		};
		let existing = match fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
			Err(Errno::NOENT) => false,
			Ok(st) => {
				let kind = T::from_raw_mode(st.st_mode);
				match self {
					Self::Other(_, true) if kind == T::Fifo => true,
					Self::File(..) | Self::Other(_, false) if matches!(kind, T::RegularFile | T::Symlink) => true,
					_ => return Err("Cannot replace this file type.".into()),
				}
			}
			Err(e) => return Err(e.into()),
		};
		if commit {
			let tmp = DecInt::new(index);
			if existing {
				fs::renameat(stage, tmp, dir, name)?;
			} else {
				fs::renameat_with(stage, tmp, dir, name, RenameFlags::NOREPLACE)?;
			}
		}
		Ok(())
	}
}
