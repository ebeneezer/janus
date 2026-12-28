// SPDX-License-Identifier: GPL-3.0-or-later
//! Bind a pending confirmation to the directory and config seen before spawn.
use super::{Path, Result};
use std::{fs, os::unix::fs::MetadataExt};

pub(super) struct Pin<'a> {
	path: &'a Path,
	two: bool,
	files: [(u64, u64); 2],
}
impl<'a> Pin<'a> {
	pub(super) fn new(path: &'a Path, two: bool) -> Result<Self> {
		let bad = "Repository path changed.";
		let parts = if two {
			&["locks", "keys", "archives", "index", "packs"][..]
		} else {
			&["data", "lock.roster", "lock.exclusive"][..]
		};
		let config = path.join(if two { "config/config" } else { "config" });
		if config.canonicalize().ok().as_deref() != Some(&config) || parts.iter().any(|p| path.join(p).is_symlink()) {
			return Err(bad);
		}
		let repo = fs::symlink_metadata(path).map_err(|_| bad)?;
		let cfg = fs::symlink_metadata(config).map_err(|_| bad)?;
		if !repo.is_dir() || !cfg.is_file() {
			return Err(bad);
		}
		Ok(Self {
			path,
			two,
			files: [(repo.dev(), repo.ino()), (cfg.dev(), cfg.ino())],
		})
	}

	pub(super) fn check(&self) -> Result<()> {
		if Self::new(self.path, self.two)?.files != self.files {
			return Err("Repository replaced.");
		}
		Ok(())
	}
}
