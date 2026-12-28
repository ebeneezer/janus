// SPDX-License-Identifier: GPL-3.0-or-later
//! Restore into a private, descriptor-pinned staging directory on the target filesystem.
mod folders;
mod leaf;
mod metadata;
mod publish;
#[cfg(test)]
mod tests;
mod warnings;
use super::{Meter, Result, target};
use folders::Folder;
pub(super) use leaf::Leaf;
pub(super) use metadata::Metadata;
use rustix::fs::{Mode, OFlags, openat};
use std::{
	collections::BTreeMap,
	os::{
		fd::{AsRawFd, OwnedFd},
		unix::fs::PermissionsExt,
	},
	path::{Path, PathBuf},
};
use warnings::Warnings;

pub(super) struct Output {
	pub stage: OwnedFd,
	pub acl: bool,
	dir: tempfile::TempDir,
	root: OwnedFd,
	pub files: BTreeMap<PathBuf, Leaf>,
	folders: BTreeMap<PathBuf, Folder>,
	deferred: usize,
	pub report: Warnings,
	pub buffer: Vec<u8>,
}
impl Output {
	pub fn new(target: &Path) -> Result<Self> {
		let root = target::base(target)?;
		let staging = format!("/proc/self/fd/{}", root.as_raw_fd());
		let dir = tempfile::Builder::new()
			.prefix(".janusd-")
			.permissions(std::fs::Permissions::from_mode(0o700))
			.tempdir_in(staging)?;
		let stage = openat(
			&root,
			dir.path().file_name().ok_or("Staging failed")?,
			OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC,
			Mode::empty(),
		)?;
		Ok(Self {
			acl: Metadata::inherited(&stage, true),
			stage,
			dir,
			root,
			files: BTreeMap::new(),
			folders: BTreeMap::new(),
			deferred: 0,
			report: Warnings::default(),
			buffer: vec![0; 131072],
		})
	}
	pub fn count(&self) -> usize {
		self.files.len() + self.folders.len()
	}
}
