// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, package, plan::Plan};
use nix::unistd::User;
use std::{
	fs::{self, File, Permissions},
	io::Write,
	os::unix::fs::{PermissionsExt, symlink},
	path::Path,
};

pub(super) fn put(path: &str, data: &[u8], mode: u32) -> Result<()> {
	let mut f = File::create_new(path)?;
	f.write_all(data)?;
	f.set_permissions(Permissions::from_mode(mode))?;
	f.sync_all()?;
	Ok(())
}
pub(super) fn write(p: &Plan, u: &User, bin: &Path) -> Result<()> {
	let gid = u.gid.as_raw();
	let uid = u.uid.as_raw();
	let dir = |path: &str, owner: u32, group: u32, mode: u32| -> Result<()> {
		fs::create_dir(path)?;
		std::os::unix::fs::chown(path, Some(owner), Some(group))?;
		fs::set_permissions(path, Permissions::from_mode(mode))?;
		Ok(())
	};
	dir("/opt/janusd", 0, 0, 0o755)?;
	fs::rename(bin, "/opt/janusd/janusd")?;
	dir("/var/lib/janus-update", 0, 0, 0o700)?;
	dir("/etc/janusd", 0, gid, 0o750)?;
	put("/etc/janusd/release.der", &package::key(), 0o644)?;
	dir("/var/lib/janusd", 0, gid, 0o700)?;
	if p.client.is_none() {
		for part in ["repositories", "keys", "cache"] {
			dir(&format!("/var/lib/janusd/{part}"), uid, gid, 0o700)?
		}
	}
	let raw = p.settings(gid)?;
	dir("/etc/janusd.d", 0, gid, 0o700)?;
	let cfg = if p.client.is_some() {
		"/etc/janusd.d/client.toml"
	} else {
		"/etc/janusd.d/server.toml"
	};
	put(cfg, raw.as_bytes(), 0o600)?;
	std::os::unix::fs::chown(cfg, Some(uid), Some(gid))?;
	symlink(cfg, "/etc/janusd.toml")?;
	fs::set_permissions("/etc/janusd.d", Permissions::from_mode(0o770))?;
	std::os::unix::fs::chown("/var/lib/janusd", Some(uid), Some(gid))?;
	Ok(())
}
