// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, erase::Locked, scope};
use std::{fs, path::Path};

pub(super) fn verify(c: &Server, path: &Path, id: &str) -> Result<bool> {
	let two = super::borg::modern(c, crate::configuration::borg::version().as_deref())?;
	if scope::protected(path, two, id)? || !scope::idle(path, two) {
		return Err("Protected or busy repository.");
	}
	Ok(two)
}

pub(super) fn shared(c: &Server, path: &Path, name: &str, id: &str) -> bool {
	c.repositories
		.iter()
		.any(|(n, p)| n != name && (p.starts_with(path) || path.starts_with(p)))
		|| [
			&c.storage.key_exports,
			&c.storage.cache,
			&c.storage.existing_root,
			&c.storage.repository_root,
		]
		.into_iter()
		.flatten()
		.any(|p| p.starts_with(path))
		|| c
			.repository_ids
			.iter()
			.any(|(n, i)| n != name && i.eq_ignore_ascii_case(id))
}

pub(super) async fn purge(c: &Server, path: &Path, id: &str, marker: &Path, expired: impl Fn() -> bool) -> Result<()> {
	if !expired() {
		return Ok(());
	}
	let two = verify(c, path, id)?;
	let op = Locked::open(c, path, id, two, false).await?;
	let check = if expired() && Server::load().ok().as_ref() == Some(c) && scope::protected(path, two, id) == Ok(false) {
		Ok(())
	} else {
		Err("Trash item changed.")
	};
	op.answer(check).await?;
	if !path
		.symlink_metadata()
		.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
		|| !expired()
	{
		return Err("Check expired repository and receipt.");
	}
	fs::remove_file(marker).map_err(|_| "Cannot clear trash receipt.")?;
	tracing::info!("expired repository purged");
	Ok(())
}
