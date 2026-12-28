// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg must release its lock at the old location before we move the directory.
use super::{Result, Server, trash};
use crate::janus_host::create::erase::Locked;
use rustix::fs::{CWD, RenameFlags, renameat_with};
use std::path::Path;

pub(super) async fn run(c: &Server, from: &Path, dest: &Path, id: &str, marker: &Path) -> Result<()> {
	let bad = "Trash destination changed.";
	let two = trash::verify(c, from, id)?;
	let op = Locked::open(c, from, id, two, true).await?;
	op.answer(Ok(())).await?;
	if Server::load().ok().as_ref() != Some(c)
		|| !marker
			.symlink_metadata()
			.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
		|| dest.parent().is_none_or(|p| p.is_symlink())
	{
		return Err(bad);
	}
	let check = |path: &Path| {
		trash::verify(c, path, id)?;
		if !two
			&& !path
				.join("lock.roster")
				.symlink_metadata()
				.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
		{
			return Err("Repository busy.");
		}
		Ok(())
	};
	check(from)?;
	let move_dir = |src: &Path, to: &Path| renameat_with(CWD, src, CWD, to, RenameFlags::NOREPLACE);
	move_dir(from, dest).map_err(|_| "Cannot move to Trash.")?;
	if let Err(e) = check(dest) {
		move_dir(dest, from).map_err(|_| "Check incomplete move to Trash.")?;
		return Err(e);
	}
	Ok(())
}
