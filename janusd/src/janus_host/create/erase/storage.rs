// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{receipt, scope},
	File, Result, save,
};
use std::{fs, path::Path};

pub(super) fn check(path: &Path, key: &Path, id: &str, two: bool) -> Result<()> {
	use rustix::fs::{Access, access};
	let writable = |p: &Path| !p.is_symlink() && access(p, Access::WRITE_OK | Access::EXEC_OK).is_ok();
	if path.canonicalize().as_deref().ok() != Some(path)
		|| scope::protected(path, two, id) != Ok(false)
		|| !receipt::matches(key, id)
		|| key.starts_with(path)
	{
		return Err("Check repository identity and key export.");
	}
	if !scope::idle(path, two) {
		return Err("Repository busy.");
	}
	if !key.parent().is_some_and(writable)
		|| !path.parent().is_some_and(writable)
		|| !writable(path)
		|| !writable(&path.join(if two { "packs" } else { "data" }))
	{
		return Err("Check repository and key directory permissions.");
	}
	Ok(())
}

pub(super) async fn rollback(file: &File, text: &str) -> Result<()> {
	let current = File::load()?;
	if current.raw != text {
		return Err("Server file changed during rollback.");
	}
	save::install(&current, &file.raw, file.cfg.clone()).await?;
	Ok(())
}

pub(super) fn finish(path: &Path, key: &Path, id: &str, two: bool) -> Result<()> {
	check(path, key, id, two)?;
	fs::remove_dir_all(path).map_err(|e| {
		tracing::error!(%e,"repository removal failed");
		"Could not fully delete repository data. Check server storage."
	})?;
	if !receipt::matches(key, id) || fs::remove_file(key).is_err() {
		return Err("Repository deleted. Check the remaining key export.");
	}
	Ok(())
}
