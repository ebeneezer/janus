// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Plan, Result, fs};
use crate::ask;

pub(super) fn confirm(p: &Plan) -> Result<bool> {
	let mut existing = false;
	for path in [
		"/etc/janusd.toml",
		"/etc/janusd.d",
		"/etc/janusd",
		"/var/lib/janusd",
		"/var/lib/janus-update",
		"/opt/janusd",
		"/etc/init.d/janusd",
		"/etc/systemd/system/janusd.service",
		"/etc/systemd/system/janusd-update.service",
		"/etc/systemd/system/janusd-update.timer",
	] {
		match fs::symlink_metadata(path) {
			Ok(_) => existing = true,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
			Err(e) => return Err(e.into()),
		}
	}
	for (nic, ip) in &p.addresses {
		println!("  {nic}  {ip}")
	}
	if p.client.is_some() {
		println!("Client HTTP 8420. Anyone with access can enroll this client until it joins.");
	} else {
		println!("Server HTTPS 8421. Anyone with access can obtain the invitation until the first peer joins.");
	}
	println!("Restrict access to trusted devices before installation. Missing prerequisites will be installed.");
	if existing {
		eprintln!(
			"Existing installation. Reinitializing stops Janus and creates a new identity.\nSettings, keys and local data move to offline backups. Old repositories will be offline.\nDo not proceed during active jobs."
		);
		if p.yes || ask("No jobs running and network trusted? Type REINITIALIZE to continue [cancel]")? != "REINITIALIZE"
		{
			return Err("Existing installation unchanged.".into());
		}
	} else if !p.yes && !ask("Trusted network ready? Install Janus [y/N]")?.eq_ignore_ascii_case("y") {
		return Err("Installation cancelled.".into());
	}
	Ok(existing)
}
