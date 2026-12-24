// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::{
	fs::{self, File},
	os::unix::fs::MetadataExt,
	path::Path,
	process::Command,
	time::Duration,
};

pub(super) fn same(a: &Path, b: &Path) -> Result<bool> {
	let (a, b) = (a.metadata()?, b.metadata()?);
	Ok(a.dev() == b.dev() && a.ino() == b.ino())
}
pub(super) fn restart(live: &Path) -> Result<()> {
	if cfg!(target_env = "musl") {
		return super::openrc::restart(live);
	}
	let cmd = || Command::new("/usr/bin/systemctl");
	if !cmd().args(["restart", "janusd.service"]).status()?.success() {
		return Err("service restart failed".into());
	}
	std::thread::sleep(Duration::from_secs(5));
	let out = cmd()
		.args(["show", "janusd.service", "-p", "MainPID", "--value"])
		.output()?;
	let pid = std::str::from_utf8(&out.stdout)?.trim().parse::<u32>()?;
	if !out.status.success() || pid <= 1 || !same(live, Path::new(&format!("/proc/{pid}/exe")))? {
		return Err("service startup failed".into());
	}
	Ok(())
}

/// A pending hard link survives an interrupted atomic swap.
pub(super) fn recover(home: &Path, start: impl FnOnce(&Path) -> Result<()>) -> Result<bool> {
	let old = home.join(".before");
	if !old.try_exists()? {
		return Ok(false);
	}
	let live = home.join("janusd");
	if same(&old, &live)? {
		fs::remove_file(old)?;
	} else {
		fs::rename(old, &live)?;
		File::open(home)?.sync_all()?;
		start(&live)?;
	}
	Ok(true)
}
