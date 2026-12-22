// SPDX-License-Identifier: GPL-3.0-or-later
//! One short-lived service instance, separate from the web and catalog mounts.
use super::{Result, Server, borg};
use std::path::Path;

pub(crate) async fn run(check: bool) -> Result<()> {
	let c = Server::load().map_err(|_| "Cannot load server settings.")?;
	let days = c.backup.prune_days;
	if !check && days == 0 {
		return Ok(());
	}
	super::scope::verify(&c, true)?;
	for path in c.repositories.values() {
		super::owner::check(path).await?;
	}
	let mut failed = false;
	for (name, path) in &c.repositories {
		if check {
			tracing::info!(repo=%name,"verified pruning access");
			continue;
		}
		if Server::load().ok().as_ref() != Some(&c) {
			return Err("Configuration changed. Retry on next pass.");
		}
		if prune(path, &c.backup).await {
			tracing::info!(repo=%name,days,"archive retention checked")
		} else {
			failed = true;
			tracing::warn!(repo=%name,"archive retention failed")
		}
	}
	if failed {
		return Err("One or more repositories failed.");
	}
	Ok(())
}

async fn prune(path: &Path, p: &crate::janus_host::Policy) -> bool {
	let Ok(mut cmd) = borg::command() else { return false };
	if super::owner::prepare(path, &mut cmd).is_err() {
		return false;
	}
	cmd.arg("prune")
		.arg("--umask=0007")
		.arg(format!("--keep-within={}d", p.prune_days))
		.arg("--keep-last=1")
		.arg(format!("--lock-wait={}", p.lock_seconds))
		.arg(path)
		.output()
		.await
		.is_ok_and(|r| r.status.success())
}
