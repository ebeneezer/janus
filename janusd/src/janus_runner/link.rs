// SPDX-License-Identifier: GPL-3.0-or-later
//! Stage a link or pipe without traversing it or opening it for I/O.
use super::Result;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, UTIME_OMIT, utimensat};
use std::{
	ffi::OsStr,
	io::Read,
	os::unix::{ffi::OsStrExt, fs::symlink},
	path::Path,
};

pub(super) fn stage<R: Read>(entry: &mut tar::Entry<R>, tmp: &Path) -> Result<()> {
	if entry.size() != 0 {
		return Err("Invalid link or pipe length".into());
	}
	if entry.header().entry_type().is_fifo() {
		use rustix::fs::{Mode, mkfifoat};
		mkfifoat(CWD, tmp, Mode::RUSR | Mode::WUSR)?;
	} else {
		let target = entry.link_name_bytes().ok_or("Missing link text")?;
		symlink(OsStr::from_bytes(&target), tmp)?;
	}
	if let Some(fields) = entry.pax_extensions()? {
		for field in fields {
			let field = field?;
			if field.key_bytes() == b"JANUS.mtime_ns" {
				let ns = field.value()?.parse::<i64>()?;
				let times = Timestamps {
					last_access: Timespec {
						tv_sec: 0,
						tv_nsec: UTIME_OMIT,
					},
					last_modification: Timespec {
						tv_sec: ns.div_euclid(1000000000),
						tv_nsec: ns.rem_euclid(1000000000),
					},
				};
				utimensat(CWD, tmp, &times, AtFlags::SYMLINK_NOFOLLOW)?;
			}
		}
	}
	Ok(())
}
