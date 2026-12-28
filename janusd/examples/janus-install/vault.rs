// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use rustix::fs::{CWD, RenameFlags, renameat_with};
use std::path::{Path, PathBuf};
mod save;

/// Offline backups grouped by parent directory, retained even on process exit.
#[derive(Default)]
pub(super) struct Vault(Vec<(PathBuf, Vec<&'static str>)>);

fn relocate(from: &Path, to: &Path) -> Result<()> {
	renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)
		.map_err(|e| format!("Cannot move {} to {} ({e})", from.display(), to.display()).into())
}

impl Vault {
	/// Save an installation after deactivation. Undo partial moves on failure.
	pub(super) fn save(alpine: bool) -> Result<Self> {
		let mut vault = Self::default();
		if let Err(cause) = vault.collect(alpine) {
			if let Err(error) = vault.restore() {
				return Err(format!("{cause}. {error}").into());
			}
			return Err(cause);
		}
		Ok(vault)
	}

	/// Attempt all remaining restores, retaining any conflicting files for recovery.
	pub(super) fn restore(&mut self) -> Result<()> {
		for (dir, names) in self.0.iter_mut().rev() {
			names.reverse();
			names.retain(|name| match relocate(&dir.join(name), &dir.with_file_name(name)) {
				Ok(()) => false,
				Err(error) => {
					eprintln!("{error}");
					true
				}
			});
			names.reverse();
		}
		if self.0.iter().any(|(_, names)| !names.is_empty()) {
			self.report();
			return Err("Incomplete restoration. Recover the remaining files manually.".into());
		}
		Ok(())
	}

	/// Print one location per parent without exposing file contents.
	pub(super) fn report(&self) {
		for (dir, names) in &self.0 {
			if !names.is_empty() {
				eprintln!("Offline backup in {}", dir.display());
			}
		}
	}
}
