// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep objects private if the requested ownership cannot be installed.
use super::{Gid, Metadata, Uid, Warnings};
use rustix::fs::Stat;
use std::path::Path;
impl Metadata {
	pub(super) fn owner(
		&self,
		st: &Stat,
		set: impl Fn(Option<Uid>, Option<Gid>) -> rustix::io::Result<()>,
		p: &Path,
		w: &mut Warnings,
	) -> bool {
		let uid = (self.uid.as_raw() != st.st_uid).then_some(self.uid);
		let gid = (self.gid.as_raw() != st.st_gid).then_some(self.gid);
		if (uid.is_none() && gid.is_none()) || set(uid, gid).is_ok() {
			return true;
		}
		if uid.is_some() && gid.is_some() {
			let group = set(None, gid);
			let user = set(uid, None);
			if group.is_ok() && user.is_ok() {
				return true;
			}
		}
		w.record(p, "owner");
		false
	}
	pub(super) fn safe_mode(&self, owned: bool, acl: bool) -> u32 {
		// Never restore setuid/setgid. Dropping sticky must not allow other writers.
		let mask = if !owned || self.omitted || acl {
			0o700
		} else if self.mode & 0o1000 != 0 {
			0o755
		} else {
			0o777
		};
		self.mode & mask
	}
}
impl Metadata {
	// chmod can reactivate inherited named ACL entries by widening their mask.
	pub fn inherited(fd: &impl std::os::fd::AsFd, default: bool) -> bool {
		use rustix::io::Errno;
		let name = if default {
			c"system.posix_acl_default"
		} else {
			c"system.posix_acl_access"
		};
		!matches!(
			rustix::fs::fgetxattr_query(fd, name),
			Err(Errno::NODATA | Errno::OPNOTSUPP)
		)
	}
	pub(super) fn exact(&self, st: &Stat) -> bool {
		let time = self.times.last_modification;
		i128::from(st.st_mtime) == i128::from(time.tv_sec) && i128::from(st.st_mtime_nsec) == i128::from(time.tv_nsec)
	}
}
