// SPDX-License-Identifier: GPL-3.0-or-later
//! Only the isolated maintenance unit switches to the repository's storage owner.
use super::Result;
use std::{fs, os::unix::fs::MetadataExt, path::Path};
use tokio::process::Command;

fn identity(path: &Path, cmd: &mut Command) -> Result<Option<std::path::PathBuf>> {
	let Some(list) = std::env::var_os("JANUSD_PRUNE_OWNERS") else {
		return Ok(None);
	};
	let data = path.join("data").symlink_metadata().map_err(|_| "Missing Borg data.")?;
	let (uid, gid) = (data.uid(), data.gid());
	if !data.is_dir() || uid == 0 || gid == 0 || !list.to_string_lossy().split(',').any(|s| s == format!("{uid}:{gid}"))
	{
		return Err("Unrecognized storage owner.");
	}
	let base = super::directory("JANUSD_BACKUP_CACHE")
		.ok_or("Missing cache.")?
		.join(uid.to_string());
	if base.is_symlink() {
		return Err("Invalid cache path.");
	}
	cmd.uid(uid).gid(gid).env("BORG_BASE_DIR", &base);
	Ok(Some(base))
}

pub(super) async fn check(path: &Path) -> Result<()> {
	let mut test = Command::new("/usr/bin/test");
	if let Some(cache) = identity(path, &mut test)? {
		let ok = test
			.arg("-w")
			.arg(path)
			.args(["-a", "-w"])
			.arg(path.join("data"))
			.args(["-a", "-w"])
			.arg(cache)
			.status()
			.await
			.is_ok_and(|s| s.success());
		if !ok {
			return Err("Check storage owner permissions.");
		}
	}
	Ok(())
}

pub(super) fn prepare(path: &Path, cmd: &mut Command) -> Result<()> {
	if identity(path, cmd)?.is_some() {
		let file = crate::janus_catalog::credential("borg-pass")
			.and_then(fs::File::open)
			.map_err(|_| "Missing credential.")?;
		cmd.env_remove("BORG_PASSCOMMAND")
			.env("BORG_PASSPHRASE_FD", "0")
			.stdin(file);
	}
	Ok(())
}
