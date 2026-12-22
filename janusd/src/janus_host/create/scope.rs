// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, managed, trash};
use rustix::fs::{Access, access};
use std::collections::BTreeMap;

pub(crate) fn verify(c: &Server, write: bool) -> Result<()> {
	if c.borg_version.as_deref() != Some("1") {
		return Err("Auto-Prune requires Borg 1.4.");
	}
	let mut pins: BTreeMap<_, _> = managed(c).map(|(name, (_, id))| (name, id)).collect();
	let ids = std::env::var("JANUSD_PRUNE_TARGETS").unwrap_or_default();
	for pair in ids.split(',').filter(|p| !p.is_empty()) {
		let (n, id) = pair.split_once('=').ok_or("Invalid Auto-Prune scope.")?;
		if id.len() != 64
			|| !id.bytes().all(|b| b.is_ascii_hexdigit())
			|| pins.insert(n.to_owned(), id.to_owned()).is_some()
		{
			return Err("Invalid Auto-Prune identity.");
		}
	}
	for (name, path) in &c.repositories {
		let id = pins.get(name).ok_or("Auto-Prune must cover every repository.")?;
		if !trash::matches(path, id) {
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
