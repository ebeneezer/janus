// SPDX-License-Identifier: GPL-3.0-or-later
//! One shot under the isolated Linux updater unit.
#[cfg(test)]
mod archive;
mod github;
mod https;
use super::platform;
mod install;
mod openrc;
#[cfg(test)]
mod rollback;
mod service;
#[cfg(test)]
mod sources;
mod storage;
mod target;
#[cfg(test)]
mod tests;
mod version;
use super::packet::Public;
use std::{
	fs::{self, File},
	path::Path,
};
type Result<T> = std::result::Result<T, crate::BoxError>;

pub(crate) async fn run() -> Result<()> {
	let home = Path::new("/opt/janusd");
	let state = Path::new("/var/lib/janus-update");
	let lock = File::open(state)?;
	lock.try_lock()?;
	if service::recover(home, service::restart)? {
		return Err("recovered interrupted update".into());
	}
	let active = version::build(&home.join("janusd")).await?;
	let key = Public::load(Path::new("/etc/janusd/release.der"))?;
	let failed = state.join("failed");
	let skip = if failed.try_exists()? {
		fs::read_to_string(&failed)?.trim().parse()?
	} else {
		0
	};
	let check = github::fetch(active, skip, &key);
	if let Some((number, bytes)) = tokio::time::timeout(std::time::Duration::from_secs(45), check).await?? {
		tracing::info!(release = number, "verified GitHub package");
		install::activate(home, &failed, number, &bytes).await?;
		if failed.try_exists()? {
			fs::remove_file(failed)?;
		}
	}
	Ok(())
}
