// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, directory, pinned, trash};
use std::{fs, io::Write, path::Path};
mod relocate;

/// Process retired repositories in the daemon or through the maintenance CLI.
pub(crate) async fn process() -> Result<()> {
	let c = Server::load().map_err(|_| "Server settings unavailable.")?;
	if c.retired.is_empty() {
		return Ok(());
	}
	let root = directory(&c.storage.existing_root).ok_or("Missing storage root.")?;
	let bin = root.join(".janus-trash");
	if !bin.is_dir() || bin.is_symlink() {
		return Err("Missing Trash.");
	}
	for (name, r) in &c.retired {
		let from = root.join(name);
		let dest = bin.join(&r.id);
		if c.repositories.contains_key(name)
			|| !pinned(&c, name, &r.id)
			|| r.requested <= 0
			|| trash::shared(&c, &from, name, &r.id)
			|| trash::shared(&c, &dest, name, &r.id)
		{
			return Err("Invalid retirement.");
		}
		let marker = bin.join(format!("{}.time", r.id));
		if from.try_exists().map_err(|_| "Cannot check repository.")? {
			relocate::run(&c, &from, &dest, &r.id, &marker).await?;
			tracing::info!(repo=%name,"moved to Trash");
		}
		if !dest.try_exists().map_err(|_| "Cannot check Trash.")? {
			continue;
		}
		let now = chrono::Utc::now().timestamp();
		if !marker.try_exists().map_err(|_| "Cannot check receipt.")? {
			trash::verify(&c, &dest, &r.id)?;
			fs::File::create_new(&marker)
				.and_then(|mut f| write!(f, "{now}"))
				.map_err(|_| "Cannot date Trash item.")?;
			continue;
		}
		if c.backup.purge_days > 0 {
			let cutoff = now - i64::from(c.backup.purge_days) * 86400;
			trash::purge(&c, &dest, &r.id, &marker, || expired(&marker, r.requested, cutoff)).await?;
		}
	}
	Ok(())
}
fn expired(marker: &Path, start: i64, cutoff: i64) -> bool {
	marker.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() <= 20)
		&& fs::read_to_string(marker)
			.ok()
			.and_then(|s| s.parse::<i64>().ok())
			.is_some_and(|t| t >= start && t <= cutoff)
}
