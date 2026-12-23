// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, directory, pinned, trash};
use std::fs;
pub(crate) fn process() -> Result<()> {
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
		if c.repositories.contains_key(name) || !pinned(&c, name, &r.id) || r.requested <= 0 {
			return Err("Invalid retirement.");
		}
		let from = root.join(name);
		let dest = bin.join(&r.id);
		if from.exists() && !dest.exists() {
			if !trash::matches(&from, &r.id) || from.join("lock.exclusive").exists() {
				tracing::warn!(repo=%name,"move deferred");
				continue;
			}
			fs::rename(&from, &dest).map_err(|_| "Cannot move to Trash.")?;
			tracing::info!(repo=%name,"moved to Trash");
		}
		if !dest.exists() || !trash::matches(&dest, &r.id) {
			continue;
		}
		let marker = bin.join(format!("{}.time", r.id));
		let now = chrono::Utc::now().timestamp();
		if !marker.exists() {
			fs::write(&marker, now.to_string()).map_err(|_| "Cannot date Trash item.")?;
			continue;
		}
		let stamp = fs::read_to_string(&marker)
			.ok()
			.and_then(|s| s.parse::<i64>().ok())
			.unwrap_or(0);
		if c.backup.purge_days > 0 && stamp >= r.requested && now - stamp >= i64::from(c.backup.purge_days) * 86400 {
			fs::remove_dir_all(&dest).map_err(|_| "Cannot purge expired trash.")?;
			let _ = fs::remove_file(&marker);
			tracing::info!(repo=%name,"purged expired repository");
		}
	}
	Ok(())
}
