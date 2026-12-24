// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, directory};
use std::{
	fs,
	path::{Path, PathBuf},
};

pub(super) fn matches(path: &Path, id: &str) -> bool {
	let cfg = path.join("config");
	path.symlink_metadata().is_ok_and(|m| m.is_dir())
		&& cfg.symlink_metadata().is_ok_and(|m| m.is_file())
		&& fs::read_to_string(cfg).is_ok_and(|s| s.lines().any(|l| l.strip_prefix("id = ") == Some(id)))
}

pub(super) fn bin(c: &Server) -> Result<PathBuf> {
	let trash = directory(&c.storage.repository_root)
		.ok_or("Missing root.")?
		.join(".trash");
	if trash.is_symlink() {
		return Err("Invalid trash path.");
	}
	Ok(trash)
}
