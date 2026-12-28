// SPDX-License-Identifier: GPL-3.0-or-later
//! Validate all repository pins before starting any maintenance.
use super::{Result, Server};
use rustix::fs::{Access, access};
use std::{fs, path::Path};

pub(super) fn protected(path: &Path, two: bool, id: &str) -> Result<bool> {
	let file = path.join(if two { "config/config" } else { "config" });
	let bad = "Check repository identity and path.";
	if id.len() != 64
		|| !id.bytes().all(|b| b.is_ascii_hexdigit())
		|| !file.is_file()
		|| file.canonicalize().ok().as_ref() != Some(&file)
	{
		return Err(bad);
	}
	let body = fs::read_to_string(file).map_err(|_| bad)?;
	let field = |name: &str| {
		body
			.lines()
			.filter_map(|l| l.split_once('='))
			.find(|(k, _)| k.trim() == name)
			.map(|(_, v)| v.trim())
	};
	if field("id") != Some(id) {
		return Err(bad);
	}
	Ok(!matches!(field("append_only"), None | Some("0" | "false" | "False")))
}

pub(crate) fn verify(c: &Server, write: bool) -> Result<()> {
	let two = c.borg_version.as_deref().ok_or("Borg unavailable.")? == "2";
	for (name, path) in &c.repositories {
		let id = c.repository_ids.get(name).ok_or("Missing repository ID.")?;
		protected(path, two, id)?;
		if write {
			for p in [path.clone(), path.join(if two { "packs" } else { "data" })] {
				if p.is_symlink() {
					return Err("Unexpected symlink.");
				}
				access(&p, Access::READ_OK | Access::WRITE_OK | Access::EXEC_OK)
					.map_err(|_| "Missing repository rights.")?;
			}
		}
	}
	Ok(())
}

pub(super) fn idle(path: &Path, two: bool) -> bool {
	if two {
		let locks = path.join("locks");
		!locks.is_symlink() && fs::read_dir(locks).is_ok_and(|mut rows| rows.next().is_none())
	} else {
		path
			.join("lock.exclusive")
			.symlink_metadata()
			.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
	}
}
