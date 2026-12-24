// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::platform::TARGET,
	Result, storage,
	version::{self, MAX_BINARY},
};
use std::{
	fs::{self, File, Permissions},
	io::{self, Cursor, Read},
	os::unix::fs::PermissionsExt,
	path::Path,
};
use zip::ZipArchive;

pub(super) fn extract(data: &[u8], path: &Path) -> Result<()> {
	let bytes = data.get(64 + TARGET.len() + 8..).ok_or("short package")?;
	let mut zip = ZipArchive::new(Cursor::new(bytes))?;
	zip.validate_header_consistency()?;
	let file = zip.by_name("janusd")?;
	let size = file.size();
	if size > MAX_BINARY || !file.is_file() {
		return Err("invalid binary".into());
	}
	let mut out = File::create_new(path)?;
	if io::copy(&mut file.take(size + 1), &mut out)? != size {
		return Err("incorrect binary size".into());
	}
	out.set_permissions(Permissions::from_mode(0o755))?;
	out.sync_all()?;
	Ok(())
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
