// SPDX-License-Identifier: GPL-3.0-or-later
mod leaf;
use super::{Meter, Result, target};
pub(super) use leaf::Leaf;
use rustix::fs::{CWD, renameat};
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
use std::{
	collections::{BTreeMap, BTreeSet},
	os::fd::OwnedFd,
	path::{Path, PathBuf},
};

pub(super) struct Output {
	pub dir: tempfile::TempDir,
	root: OwnedFd,
	pub files: BTreeMap<PathBuf, Leaf>,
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
			files: BTreeMap::new(),
			folders: BTreeSet::new(),
		})
	}
	pub fn publish(&self, m: &Meter) -> Result<()> {
		for p in self.files.keys().chain(&self.folders) {
			if p.ancestors().skip(1).any(|a| self.files.contains_key(a))
				|| self.folders.contains(p) && self.files.contains_key(p)
			{
				return Err("Conflicting archive paths".into());
			}
		}
		for d in &self.folders {
			target::directory(&self.root, d)?;
		}
		for commit in [false, true] {
			m.check()?;
			for (f, leaf) in &self.files {
				let Leaf::Staged(staged, pipe) = leaf else { continue };
				let d = target::directory(&self.root, f.parent().ok_or("invalid path")?)?;
				let name = f.file_name().ok_or("Invalid name")?;
				target::replaceable(&d, Path::new(name), *pipe)?;
				if commit {
					renameat(CWD, staged, &d, name)
						.map_err(|_| "Publication stopped. Some files may have been replaced.")?;
				}
			}
		}
		Ok(())
	}
}
#[cfg(test)]
mod tests;
