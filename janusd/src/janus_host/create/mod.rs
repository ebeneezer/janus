// SPDX-License-Identifier: GPL-3.0-or-later
//! Managed Borg repositories. The client supplies only a logical name.
mod borg;
mod prune;
mod scope;
pub(crate) use prune::run as prune;
mod schedule;
pub(crate) use schedule::maintenance;
pub(super) mod compact;
pub(super) mod jobs;
mod operation;
mod space;
pub(crate) use scope::verify;
mod purge;
mod receipt;
mod retired;
pub(crate) use retired::{Retired, process};
mod erase;
pub(crate) use erase::confirmation;
mod remove;
mod trash;
pub(crate) use purge::worker;
mod provision;
mod routes;
mod stage;
use super::{Result, Server};
pub(super) use routes::{client, server};
use std::path::PathBuf;

fn valid(name: &str) -> bool {
	name.len() <= 64
		&& name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
		&& name.bytes().all(|x| x.is_ascii_alphanumeric() || b"-_.".contains(&x))
}
fn directory(value: &Option<PathBuf>) -> Option<PathBuf> {
	let p = value.clone()?;
	(p.is_absolute() && p.parent().is_some() && p.is_dir() && p.canonicalize().ok()? == p).then_some(p)
}

pub(crate) fn can_create(c: &Server) -> bool {
	borg::modern(c, crate::configuration::borg::version().as_deref()).is_ok()
		&& directory(&c.storage.repository_root).is_some()
		&& directory(&c.storage.key_exports).is_some()
		&& crate::janus_catalog::credential("borg-pass").is_ok_and(|p| p.is_file())
}

pub(crate) fn managed(c: &Server) -> impl Iterator<Item = (String, (PathBuf, String))> + '_ {
	let root = directory(&c.storage.repository_root);
	c.repository_ids.iter().filter_map(move |(name, id)| {
		if !valid(name) || id.len() != 64 || !id.bytes().all(|x| x.is_ascii_hexdigit()) {
			return None;
		}
		let path = root.as_ref()?.join(name);
		if c.repositories.get(name)? != &path || path.is_symlink() {
			return None;
		}
		Some((name.clone(), (path, id.clone())))
	})
}
