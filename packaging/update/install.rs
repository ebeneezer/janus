// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::platform::TARGET,
	Result, storage,
	version::{self, MAX_BINARY},
};
use std::{
	fs::{self, File},
	path::Path,
};

pub(super) fn extract(data: &[u8], path: &Path) -> Result<()> {
	super::super::envelope::extract(data, TARGET, path, MAX_BINARY)
}

pub(super) async fn activate(home: &Path, failed: &Path, n: u64, data: &[u8]) -> Result<()> {
	let stage = tempfile::tempdir_in(home)?;
	let new = stage.path().join("after");
	extract(data, &new)?;
	if version::build(&new).await? != n || super::target::identify(&new).await? != TARGET {
		return Err("version mismatch".into());
	}
	swap(home, failed, n, &new, super::service::restart)
}
pub(super) fn swap(
	home: &Path,
	failed: &Path,
	n: u64,
	new: &Path,
	mut restart: impl FnMut(&Path) -> Result<()>,
) -> Result<()> {
	let live = home.join("janusd");
	fs::hard_link(&live, home.join(".before"))?;
	File::open(home)?.sync_all()?;
	fs::rename(new, &live)?;
	File::open(home)?.sync_all()?;
	if let Err(e) = restart(&live) {
		let marker = storage::replace(failed, n.to_string().as_bytes());
		super::service::recover(home, restart)?;
		marker?;
		return Err(e);
	}
	fs::remove_file(home.join(".before"))?;
	File::open(home)?.sync_all()?;
	tracing::info!(release = n, "activated janusd");
	Ok(())
}
