// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use nix::unistd::{Gid, Uid, fchown};
use std::{
	fs::{self, File, Permissions},
	io::Write,
	os::unix::fs::{OpenOptionsExt, PermissionsExt},
	process::Stdio,
};

fn encrypt(name: &str, data: &[u8]) -> Result<Vec<u8>> {
	let mut child = crate::command("/usr/bin/systemd-creds")
		.args(["--with-key=host", &format!("--name={name}"), "encrypt", "-", "-"])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()?;
	let sent = child.stdin.take().ok_or("Missing private pipe")?.write_all(data);
	let output = child.wait_with_output()?;
	sent?;
	if !output.status.success() || output.stdout.is_empty() {
		return Err("Could not encrypt the server credential".into());
	}
	Ok(output.stdout)
}

pub(super) fn install(identity: &[u8], pass: &[u8], alpine: bool, gid: u32) -> Result<()> {
	let mut created = Vec::new();
	let result: Result<()> = (|| {
		for (name, data) in [("identity", identity), ("borg-pass", pass)] {
			let suffix = if alpine { "" } else { ".cred" };
			let path = format!("/etc/janusd/{name}{suffix}");
			let mut file = File::options().write(true).create_new(true).mode(0o600).open(&path)?;
			created.push(path);
			if alpine {
				file.write_all(data)?;
				fchown(&file, Some(Uid::from_raw(0)), Some(Gid::from_raw(gid)))?;
				file.set_permissions(Permissions::from_mode(0o640))?;
			} else {
				file.write_all(&encrypt(name, data)?)?;
			}
			file.sync_all()?;
		}
		File::open("/etc/janusd")?.sync_all()?;
		Ok(())
	})();
	if result.is_err() {
		for path in created {
			fs::remove_file(path)?;
		}
	}
	result
}
