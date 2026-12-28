// SPDX-License-Identifier: GPL-3.0-or-later
//! Only the output directory is temporary. Borg owns all repository locks.
use super::{Path, PathBuf, Result};
use std::fs;

pub(super) fn revision(root: &Path) -> Result<u64> {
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

pub(super) fn location(root: &Path, name: &str) -> Result<PathBuf> {
	if name.is_empty() || name.contains("::") {
		return Err("invalid archive name".into());
	}
	let mut target = root.as_os_str().to_owned();
	target.push("::");
	target.push(name.replace('{', "{{").replace('}', "}}"));
	Ok(target.into())
}

impl super::Source {
	/// Dump legacy item blocks into a private working directory.
	pub(in crate::janus_index) async fn dump(&self, name: &str) -> Result<(tempfile::TempDir, Vec<String>)> {
		let work = tempfile::tempdir_in(&self.dir)?;
		let target = location(&self.repo, name)?;
		let mut child = super::command::borg(work.path())?
			.args(["debug", "dump-archive-items", "--show-version"])
			.arg(target)
			.stdout(std::process::Stdio::piped())
			.stderr(std::process::Stdio::piped())
			.spawn()?;
		let data = super::command::read(&mut child, false).await?;
		self.check()?;
		let ids = super::blocks::collect(work.path(), &data)?;
		Ok((work, ids))
	}
}
