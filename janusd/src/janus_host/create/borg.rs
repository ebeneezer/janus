// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::{path::Path, process::Stdio};
use tokio::process::Command;

pub(super) fn command(cfg: &crate::configuration::Server) -> Result<Command> {
	let pass = crate::janus_catalog::credential("borg-pass").map_err(|_| "Missing credential.")?;
	if !std::fs::read_to_string(&pass).is_ok_and(|p| !p.trim().is_empty()) {
		return Err("Missing Borg passphrase.");
	}
	let mut cmd = Command::new("borg");
	if let Some(dir) = &cfg.storage.cache {
		cmd.env("BORG_BASE_DIR", dir);
	}
	cmd.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()))
		.stdin(Stdio::null())
		.kill_on_drop(true);
	Ok(cmd)
}

/// Only advertise repository formats the indexer can read.
pub(super) fn modern(cfg: &super::Server, version: Option<&str>) -> Result<bool> {
	match (cfg.borg_version.as_deref(), version) {
		(Some("1"), Some(v)) if v.starts_with("borg 1.4.") => Ok(false),
		(Some("2"), Some("borg 2.0.0b25")) => Ok(true),
		_ => Err("Unsupported or changed Borg version."),
	}
}

pub(super) async fn init(repo: &Path, cfg: &super::Server) -> Result<(String, Vec<u8>)> {
	let two = modern(cfg, crate::configuration::borg::probe().await.as_deref())?;
	let mut init = command(cfg)?;
	if two {
		init.args([
			"repo-create",
			"-e",
			"aes256-ocb",
			"--id-hash=sha256",
			"--key-location=repokey",
			"-r",
		]);
	} else {
		init.args(["init", "--encryption=repokey-blake2"]);
	}
	if !init.arg(repo).output().await.is_ok_and(|o| o.status.success()) {
		return Err("Unable to initialize an encrypted repository.");
	}
	super::receipt::export(command(cfg)?, repo, two).await
}
