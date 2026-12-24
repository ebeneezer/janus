// SPDX-License-Identifier: GPL-3.0-or-later
use super::{File, Result, receipt, save, trash};
use std::{fs, path::Path};

pub(super) fn ready(key: &Path, path: &Path) -> bool {
	use rustix::fs::{Access, access};
	let writable = |p: &Path| access(p, Access::WRITE_OK | Access::EXEC_OK).is_ok();
	key.parent().is_some_and(writable) && writable(path) && writable(&path.join("data"))
}

pub(super) fn stage(from: &Path, to: &Path) -> Result<()> {
	use rustix::fs::{CWD, RenameFlags, renameat_with};
	renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE).map_err(|_| "Cannot move repository safely.")
}

pub(super) async fn rollback(file: &File, text: &str, path: &Path, staged: &Path) -> Result<()> {
	stage(staged, path)?;
	let current = File::load()?;
	if current.raw != text {
		return Err("Server file changed during rollback.");
	}
	save::install(&current, &file.raw, file.cfg.clone()).await?;
	Ok(())
}

pub(super) fn finish(path: &Path, key: &Path, id: &str) -> Result<()> {
	let err = "Deletion incomplete. Check storage and key export on the server.";
	if !trash::matches(path, id) || !receipt::matches(key, id) {
		return Err(err);
	}
	fs::remove_dir_all(path).map_err(|_| err)?;
	fs::remove_file(key).map_err(|_| err)
}
