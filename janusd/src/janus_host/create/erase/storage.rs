// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{receipt, scope},
	File, Path, Result, Server, save,
};
use rustix::fs::{Access, access};

pub(super) fn key(path: &Path, id: &str) -> Result<()> {
	if !receipt::matches(path, id) || !path.parent().is_some_and(writable) {
		return Err("Check repository key export.");
	}
	Ok(())
}
fn writable(p: &Path) -> bool {
	!p.is_symlink() && access(p, Access::WRITE_OK | Access::EXEC_OK).is_ok()
}
pub(super) fn check(path: &Path, k: &Path, id: &str, two: bool) -> Result<()> {
	key(k, id)?;
	if k.starts_with(path) || scope::protected(path, two, id)? || !scope::idle(path, two) {
		return Err("Repository protected or busy.");
	}
	Ok(())
}

pub(super) fn gone(path: &Path) -> bool {
	path
		.symlink_metadata()
		.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

pub(super) async fn rollback(file: &File, text: &str, path: &Path, id: &str, two: bool) -> Result<()> {
	let current = File::load()?;
	if current.raw != text || scope::protected(path, two, id).is_err() {
		return Err("Check repository and configuration before recovery.");
	}
	save::install(&current, &file.raw, file.cfg.clone()).await?;
	Ok(())
}

pub(super) fn target(c: &Server, path: &Path, id: &str, two: bool) -> Result<()> {
	validate(c, path, id, two)?;
	if !path.parent().is_some_and(writable)
		|| !writable(path)
		|| !writable(&path.join(if two { "packs" } else { "data" }))
	{
		return Err("Check storage permissions.");
	}
	Ok(())
}
pub(super) fn validate(c: &Server, path: &Path, id: &str, two: bool) -> Result<()> {
	if Server::load().ok().as_ref() != Some(c) || scope::protected(path, two, id)? {
		return Err("Configuration or repository changed.");
	}
	Ok(())
}
