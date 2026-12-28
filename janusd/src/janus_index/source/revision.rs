// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg 2 publishes archive IDs in a directory, with no global manifest.
use super::{Path, Result, Source, view};
use std::{fs, os::unix::fs::MetadataExt};

type Stamp = (u64, u64, i64, i64);

#[derive(PartialEq)]
pub(in crate::janus_index) enum Revision {
	Legacy(u64),
	Modern([Stamp; 2]),
}

impl Revision {
	pub(super) fn modern(path: &Path) -> Result<Self> {
		let stamp = |part: &str| -> Result<Stamp> {
			let f = fs::metadata(path.join(part))?;
			Ok((f.dev(), f.ino(), f.ctime(), f.ctime_nsec()))
		};
		Ok(Self::Modern([stamp("archives")?, stamp("config/config")?]))
	}
}

impl Source {
	/// Refuse to publish if the directory or configuration changed during a read.
	pub(in crate::janus_index) fn check(&self) -> Result<()> {
		let now = match self.tx {
			Revision::Legacy(_) => Revision::Legacy(view::revision(&self.repo)?),
			Revision::Modern(_) => Revision::modern(&self.repo)?,
		};
		if now != self.tx {
			return Err("repository busy".into());
		}
		Ok(())
	}
}

/// Validate the actual repository. The inventory command takes the Borg lock
/// itself, including normal recovery of stale local locks.
pub(in crate::janus_index) async fn prepare(c: &crate::configuration::Server, name: &str, path: &Path) -> Result<()> {
	let parts = match c.borg_version.as_deref() {
		Some("1") => &["config", "data", "lock.exclusive", "lock.roster"][..],
		Some("2") => &["config", "config/config", "locks", "archives", "packs"][..],
		_ => return Err("incompatible Borg".into()),
	};
	let text = path.to_str().ok_or("repository identity changed")?;
	if path.canonicalize()? != path
		|| text.contains("::")
		|| text.contains(['{', '}'])
		|| parts.iter().any(|p| path.join(p).is_symlink())
		|| (c.repository_ids.contains_key(name) && !crate::janus_catalog::backup::pinned(c, name, path))
	{
		return Err("repository identity changed".into());
	}
	Ok(())
}
