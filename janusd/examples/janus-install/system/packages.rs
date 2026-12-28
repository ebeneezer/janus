// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Plan, Result, command, run};
pub(super) fn ensure(p: &Plan) -> Result<()> {
	let mut names = Vec::new();
	for (check, cmd, name) in [
		(p.local.is_none(), "curl", "curl"),
		(true, "openssl", "openssl"),
		(!p.alpine, "adduser", "adduser"),
		(p.client.is_none(), "borg", "borgbackup"),
	] {
		if check
			&& command(cmd)
				.arg(if cmd == "openssl" { "version" } else { "--version" })
				.output()
				.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
		{
			names.push(name)
		}
	}
	if !Path::new("/etc/ssl/certs/ca-certificates.crt").is_file() {
		names.push("ca-certificates")
	}
	if names.is_empty() {
		return Ok(());
	}
	if p.alpine {
		names.insert(0, "add");
		return run("apk", &names);
	}
	run("apt-get", &["update"])?;
	let result = command("apt-get")
		.env("DEBIAN_FRONTEND", "noninteractive")
		.args(["install", "--no-install-recommends", "--no-remove", "-y"])
		.args(names)
		.status()?;
	if !result.success() {
		return Err("Unable to install prerequisites.".into());
	}
	Ok(())
}
