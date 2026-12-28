// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, command, plan::Plan, run};
use std::{fs, path::Path};
mod account;
pub(super) use account::user;

pub(super) fn detect() -> Result<bool> {
	let os = fs::read_to_string("/etc/os-release")?;
	let id = os
		.lines()
		.find_map(|s| s.strip_prefix("ID="))
		.unwrap_or("")
		.trim_matches('"');
	let alpine = match id {
		"debian" => false,
		"alpine" => true,
		_ => return Err("Requires Debian or Alpine Linux.".into()),
	};
	println!("Detected {id}.");
	Ok(alpine)
}
pub(super) fn require(p: &Plan) -> Result<()> {
	let init = if p.alpine {
		"/run/openrc/softlevel"
	} else {
		"/run/systemd/system"
	};
	if !Path::new(init).exists() {
		return Err(format!("Boot with the native service manager ({init} missing).").into());
	}
	if !p.alpine && p.client.is_none() && !Path::new("/usr/bin/systemd-creds").exists() {
		return Err("Server requires systemd-creds.".into());
	}
	packages::ensure(p)?;
	if p.client.is_none() {
		let out = command("borg").arg("--version").output()?;
		if !out.status.success()
			|| janusd::janus_borg::series_from_version_string(std::str::from_utf8(&out.stdout)?).is_none()
		{
			return Err("Server requires Borg 1.4.x or 2.0.0b25.".into());
		}
	}
	Ok(())
}
mod packages;
