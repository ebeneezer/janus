// SPDX-License-Identifier: GPL-3.0-or-later
//! Run only the installed Borg series selected on this server.
use super::{Result, credential};
use janusd::janus_borg::{BorgSeries, probe_version};
use std::{
	path::Path,
	process::{Command, Stdio},
};
pub(super) async fn series(pin: Option<&str>) -> Result<BorgSeries> {
	let ver = match pin {
		Some("1") => BorgSeries::V1_4,
		Some("2") => BorgSeries::V2_0B,
		_ => return Err("missing Borg series".into()),
	};
	probe_version("borg", ver).await?;
	Ok(ver)
}
pub(super) fn command(cache: Option<&Path>) -> Result<Command> {
	let mut cmd = Command::new("borg");
	cmd.stdin(Stdio::null());
	if let Some(dir) = cache {
		cmd.env("BORG_BASE_DIR", dir);
	}
	let pass = credential("borg-pass")?;
	if pass.is_file() {
		cmd.env_remove("BORG_PASSPHRASE")
			.env_remove("BORG_PASSPHRASE_FD")
			.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()));
	}
	Ok(cmd)
}
pub(super) fn id(path: &Path, v2: bool) -> Option<String> {
	let dir = path.join("config");
	let file = if v2 { dir.join("config") } else { dir.clone() };
	if !path.is_absolute() || path.is_symlink() || dir.is_symlink() || file.is_symlink() {
		return None;
	}
	std::fs::read_to_string(file).ok()?.lines().find_map(|line| {
		let id = line.strip_prefix("id = ")?;
		(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| id.to_owned())
	})
}
