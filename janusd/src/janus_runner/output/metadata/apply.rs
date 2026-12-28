// SPDX-License-Identifier: GPL-3.0-or-later
//! Restore only on new objects. Apply times before ownership can revoke access.
use super::{Metadata, Result, Warnings};
use rustix::fs::{self, AtFlags, Mode, XattrFlags};
use std::{os::fd::AsFd, path::Path};

impl Metadata {
	pub fn apply(&self, fd: &impl AsFd, p: &Path, w: &mut Warnings, acl: bool) -> Result<()> {
		let mut omitted = self.omitted;
		for (k, v) in &self.attrs {
			omitted |= fs::fsetxattr(fd, k.as_slice(), v, XattrFlags::empty()).is_err();
		}
		if omitted {
			w.record(p, "xattrs")
		}
		let set = fs::futimens(fd, &self.times);
		let st = fs::fstat(fd)?;
		if set.is_err() || !self.exact(&st) {
			w.record(p, "time")
		}
		let owned = self.owner(&st, |u, g| fs::fchown(fd, u, g), p, w);
		let mode = self.safe_mode(owned, acl);
		let failed = st.st_mode & 0o7777 != mode && fs::fchmod(fd, Mode::from_raw_mode(mode)).is_err();
		if self.mode != mode || failed {
			w.record(p, "mode")
		}
		Ok(())
	}

	pub fn special(&self, fd: &impl AsFd, index: usize, p: &Path, w: &mut Warnings) -> Result<()> {
		use rustix::path::DecInt;
		let name = DecInt::new(index);
		let name = name.as_c_str();
		let flags = AtFlags::SYMLINK_NOFOLLOW;
		if self.omitted || !self.attrs.is_empty() {
			w.record(p, "xattrs")
		}
		let set = fs::utimensat(fd, name, &self.times, flags);
		let st = fs::statat(fd, name, flags)?;
		if set.is_err() || !self.exact(&st) {
			w.record(p, "time")
		}
		self.owner(&st, |u, g| fs::chownat(fd, name, u, g, flags), p, w);
		if st.st_mode & 0o7777 != self.mode {
			w.record(p, "mode")
		}
		Ok(())
	}
}
