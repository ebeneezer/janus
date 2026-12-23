// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, directory};
use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

pub(super) fn matches(path: &Path, id: &str) -> bool {
	let cfg = path.join("config");
	!path.is_symlink()
		&& !cfg.is_symlink()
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

pub(super) fn destination(c: &Server, path: &Path, id: &str) -> Result<PathBuf> {
	if !matches(path, id) || path.join("lock.exclusive").exists() {
		return Err("Repository busy or identity changed.");
	}
	let trash = bin(c)?;
	fs::create_dir_all(&trash).map_err(|_| "Cannot open trash.")?;
	let dest = trash.join(id);
	if dest.symlink_metadata().is_ok() {
		return Err("Already in trash.");
	}
	Ok(dest)
}

pub(super) fn record(c: &Server, name: &str, id: &str) -> Result<()> {
	let failure = "Moved to trash. Check retention marker on the server.";
	let mark = directory(&c.storage.key_exports)
		.ok_or(failure)?
		.join(format!("trash-{id}"));
	let mut file = fs::File::create_new(mark).map_err(|_| failure)?;
	let time = chrono::Utc::now().timestamp();
	writeln!(file, "{time} {name}")
		.and_then(|_| file.sync_all())
		.map_err(|_| failure)
}
