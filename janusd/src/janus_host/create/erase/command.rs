// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg's exclusive repository lock protects its own identification and confirmation.
use super::{Path, Result, Server};
use std::process::Stdio;
use tokio::process::{Child, Command};

pub(super) const PROMPT: &str = "BORG_DELETE_I_KNOW_WHAT_I_AM_DOING";

pub(super) fn start(c: &Server, path: &Path, two: bool, dry: bool) -> Result<Child> {
	let target = path.to_str().ok_or("Invalid repository path.")?;
	// A 1.4 archive selector would bypass repository confirmation.
	if !path.is_absolute() || target.contains("::") || target.contains(['{', '}', '\n', '\r']) {
		return Err("Ambiguous Borg location.");
	}
	let mut cmd = if crate::janus_catalog::credential("borg-pass").is_ok_and(|p| p.is_file()) {
		super::super::borg::command(c)?
	} else {
		// Existing unencrypted repositories need no passphrase.
		let mut cmd = Command::new("borg");
		if let Some(dir) = &c.storage.cache {
			cmd.env("BORG_BASE_DIR", dir);
		}
		cmd.env_remove("BORG_PASSCOMMAND");
		cmd
	};
	cmd.arg(if two { "repo-delete" } else { "delete" })
		.args(["--show-version", "--log-json", "--umask=0007"])
		.arg(format!("--lock-wait={}", c.backup.lock_seconds.min(5)));
	if dry {
		cmd.arg("--dry-run");
	}
	if two {
		cmd.arg("--repo");
	}
	cmd.arg(path)
		.env("LC_ALL", "C.UTF-8")
		.env_remove(PROMPT)
		.env_remove("BORG_REPO")
		.env_remove("BORG_PASSPHRASE")
		.env_remove("BORG_PASSPHRASE_FD")
		.stdin(Stdio::piped())
		.stdout(Stdio::null())
		.stderr(Stdio::piped())
		.kill_on_drop(false)
		.spawn()
		.map_err(|_| "Cannot start Borg.")
}
