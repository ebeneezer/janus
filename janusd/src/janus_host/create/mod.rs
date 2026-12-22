// SPDX-License-Identifier: GPL-3.0-or-later
//! Managed Borg 1.4 repositories. The client supplies only a logical name.
mod borg;
mod owner;
mod prune;
mod scope;
pub(crate) use prune::run as prune;
pub(crate) use scope::verify;
mod purge;
mod receipt;
mod retired;
pub(crate) use retired::{Retired, process};
mod remove;
mod trash;
pub(crate) use purge::worker;
mod provision;
mod routes;
mod stage;
use super::{Result, Server};
pub(super) use routes::{client, server};
use std::{env, path::PathBuf};

fn valid(name: &str) -> bool {
	name.len() <= 64
		&& name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
		&& name.bytes().all(|x| x.is_ascii_alphanumeric() || b"-_.".contains(&x))
}
fn directory(key: &str) -> Option<PathBuf> {
	let p = PathBuf::from(env::var_os(key)?);
	(p.is_absolute() && p.parent().is_some() && p.is_dir() && p.canonicalize().ok()? == p).then_some(p)
}

pub(crate) fn can_create(c: &Server) -> bool {
	c.borg_version.as_deref() == Some("1")
		&& directory("JANUSD_REPOSITORY_ROOT").is_some()
		&& directory("JANUSD_KEY_EXPORTS").is_some()
		&& directory("JANUSD_BACKUP_CACHE").is_some()
		&& crate::janus_catalog::credential("borg-pass").is_ok_and(|p| p.is_file())
}

pub(crate) fn managed(c: &Server) -> impl Iterator<Item = (String, (PathBuf, String))> + '_ {
	let root = directory("JANUSD_REPOSITORY_ROOT");
	c.managed_ids.iter().filter_map(move |(name, id)| {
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
