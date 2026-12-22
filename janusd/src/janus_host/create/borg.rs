// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::{path::Path, process::Stdio};
use tokio::process::Command;

pub(super) fn command() -> Result<Command> {
	let pass = crate::janus_catalog::credential("borg-pass").map_err(|_| "Missing credential.")?;
	if !std::fs::read_to_string(&pass).is_ok_and(|p| !p.trim().is_empty()) {
		return Err("Missing Borg passphrase.");
	}
	let mut cmd = Command::new("borg");
	cmd.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()))
		.env(
			"BORG_BASE_DIR",
			super::directory("JANUSD_BACKUP_CACHE").ok_or("Missing cache.")?,
		)
		.stdin(Stdio::null())
		.kill_on_drop(true);
	Ok(cmd)
}

pub(super) async fn init(repo: &Path, quota: u32) -> Result<(String, Vec<u8>)> {
	let error = "Unable to initialize an encrypted repository.";
	let version = command()?.arg("--version").output().await.map_err(|_| error)?;
	if !version.status.success() || !version.stdout.starts_with(b"borg 1.4.") {
		return Err("Borg 1.4 is required.");
	}
	let mut init = command()?;
	init.args(["init", "--append-only", "--encryption=repokey-blake2"]);
	if quota > 0 {
		init.arg(format!("--storage-quota={quota}G"));
	}
	let out = init.arg(repo).output().await.map_err(|_| error)?;
	if !out.status.success() {
		return Err(error);
	}
	let error = "Unable to export encrypted key.";
	let key = command()?
		.args(["key", "export"])
		.arg(repo)
		.arg("-")
		.output()
		.await
		.map_err(|_| error)?;
	let id = std::str::from_utf8(&key.stdout)
		.ok()
		.and_then(|s| s.lines().next())
		.and_then(|s| s.strip_prefix("BORG_KEY "))
		.ok_or(error)?;
	if !key.status.success() || id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
		return Err(error);
	}
	Ok((id.to_owned(), key.stdout))
}
