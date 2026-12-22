// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Meter, Result, target};
use rustix::fs::{CWD, renameat};
use std::{
	collections::BTreeSet,
	os::fd::{AsRawFd, OwnedFd},
	path::{Path, PathBuf},
};

pub(super) struct Output {
	pub dir: tempfile::TempDir,
	root: OwnedFd,
	pub files: BTreeSet<PathBuf>,
	pub folders: BTreeSet<PathBuf>,
}
impl Output {
	pub fn new(target: &Path) -> Result<Self> {
		let root = target::base(target)?;
		#[cfg(target_os = "linux")]
		let staging = PathBuf::from(format!("/proc/self/fd/{}", root.as_raw_fd()));
		#[cfg(not(target_os = "linux"))]
		let staging = target.to_owned();
		let dir = tempfile::Builder::new().prefix(".janusd-").tempdir_in(staging)?;
		Ok(Self {
			dir,
			root,
			files: BTreeSet::new(),
			folders: BTreeSet::new(),
		})
	}
	pub fn publish(&self, m: &Meter) -> Result<()> {
		for d in &self.folders {
			target::directory(&self.root, d)?;
		}
		for f in &self.files {
			let d = target::directory(&self.root, f.parent().ok_or("invalid path")?)?;
			target::replaceable(&d, Path::new(f.file_name().ok_or("no file name")?))?;
		}
		m.check()?;
		for f in &self.files {
			let d = target::directory(&self.root, f.parent().ok_or("invalid path")?)?;
			let name = f.file_name().ok_or("Invalid name")?;
			target::replaceable(&d, Path::new(name))?;
			renameat(CWD, self.dir.path().join(f), &d, name)
				.map_err(|_| "Publication stopped. Some files may have been replaced.")?;
		}
		Ok(())
	}
}
