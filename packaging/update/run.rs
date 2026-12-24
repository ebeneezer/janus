// SPDX-License-Identifier: GPL-3.0-or-later
//! One shot under the isolated Linux updater unit.
#[cfg(test)]
mod archive;
mod github;
mod https;
use super::platform;
mod install;
mod network;
mod openrc;
mod peers;
#[cfg(test)]
mod rollback;
mod select;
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
	let relay = state.join("relay");
	let server = relay.is_dir();
	let local = if server { relay.as_path() } else { state }.join("latest.janus");
	let targets = if server { vec![] } else { peers::poll().await };
	let mut sources = storage::inbox(state)?;
	if server && local.try_exists()? {
		sources.push(local.clone())
	}
	let mut best = select::Choice::find(&key, active, skip, &sources, &targets).await;
	let online = best.online(&key, skip).await;
	if best.number > active {
		install::activate(home, &failed, best.number, &best.data).await?;
		if !server {
			storage::replace(&local, &best.data)?
		}
		if failed.try_exists()? {
			fs::remove_file(failed)?
		}
		for path in sources {
			if path != local && storage::read(&path).is_ok_and(|d| d == best.data) {
				fs::remove_file(path)?
			}
		}
	}
	peers::distribute(&targets, best.number, &local, &key).await;
	if best.number > active { Ok(()) } else { online }
}
