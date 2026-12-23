// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, trash};
use rustix::fs::{Access, access};

pub(crate) fn verify(c: &Server, write: bool) -> Result<()> {
	if c.borg_version.as_deref() != Some("1") {
		return Err("Auto-Prune requires Borg 1.4.");
	}
	for (name, path) in &c.repositories {
		let id = c
			.repository_ids
			.get(name)
			.ok_or("Auto-Prune must cover every repository.")?;
		if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) || !trash::matches(path, id) {
			return Err("Check Auto-Prune repository identities.");
		}
		if write {
			for p in [path.clone(), path.join("data")] {
				access(&p, Access::READ_OK | Access::WRITE_OK | Access::EXEC_OK)
					.map_err(|_| "Missing Auto-Prune rights.")?;
			}
		}
	}
	Ok(())
}
