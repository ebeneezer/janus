// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg's temporary locks and indexes belong to a private directory.
use super::{Path, PathBuf, Result};
use std::{fs, os::unix::fs::symlink};
pub(super) fn revision(root: &Path) -> Result<u64> {
	if root.join("lock.exclusive").try_exists()? {
		return Err("repository busy".into());
	}
	let mut tx = None;
	for entry in fs::read_dir(root)? {
		if let Some(n) = entry?
			.file_name()
			.to_str()
			.and_then(|n| n.strip_prefix("index."))
			.and_then(|v| v.parse::<u64>().ok())
		{
			tx = tx.max(Some(n));
		}
	}
	tx.ok_or_else(|| "Borg failed".into())
}
pub(super) fn location(root: &Path, work: &Path, name: &str) -> Result<PathBuf> {
	let tx = revision(root)?;
	let view = work.join("repo");
	fs::create_dir(&view)?;
	for file in ["config", "data"] {
		symlink(root.join(file), view.join(file))?;
	}
	for prefix in ["index", "hints", "integrity"] {
		let file = format!("{prefix}.{tx}");
		if root.join(&file).try_exists()? {
			symlink(root.join(&file), view.join(file))?;
		}
	}
	if name.is_empty() {
		return Ok(view);
	}
	let mut target = view.into_os_string();
	target.push("::");
	target.push(name);
	Ok(target.into())
}

impl super::Source {
	/// Dump legacy item blocks into a private working directory.
	pub(in crate::janus_index) async fn dump(&self, name: &str) -> Result<tempfile::TempDir> {
		let work = tempfile::tempdir_in(&self.dir)?;
		let target = location(&self.repo, work.path(), name)?;
		let ok = super::command::borg(work.path())?
			.args(["debug", "dump-archive-items"])
			.arg(target)
			.status()
			.await?;
		self.check()?;
		if !ok.success() {
			return Err("Borg failed".into());
		}
		Ok(work)
	}
}
