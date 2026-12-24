// SPDX-License-Identifier: GPL-3.0-or-later
//! Hourly server-side retention.
use super::{Result, Server, borg};
use std::path::Path;

pub(crate) async fn hourly() {
	loop {
		let delay = 3600 - chrono::Utc::now().timestamp().rem_euclid(3600);
		tokio::time::sleep(std::time::Duration::from_secs(delay as u64)).await;
		if let Ok(file) = super::super::disk::File::load()
			&& file.cfg.backup.prune_days > 0
			&& let Err(e) = run(false).await
		{
			tracing::warn!(%e,"prune deferred")
		}
	}
}

pub(crate) async fn run(check: bool) -> Result<()> {
	let c = Server::load().map_err(|_| "Cannot load server settings.")?;
	if janusd::janus_borg::probe_version("borg", janusd::janus_borg::BorgSeries::V1_4)
		.await
		.is_err()
	{
		return Err("Pruning requires Borg 1.4.");
	}
	let days = c.backup.prune_days;
	if !check && days == 0 {
		return Ok(());
	}
	super::scope::verify(&c, true)?;
	let mut failed = false;
	for (name, path) in &c.repositories {
		if check {
			tracing::info!(repo=%name,"verified pruning access");
			continue;
		}
		if Server::load().ok().as_ref() != Some(&c) {
			return Err("Configuration changed. Retry on next pass.");
		}
		if prune(path, &c).await {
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

async fn prune(path: &Path, c: &Server) -> bool {
	let p = &c.backup;
	let Ok(mut cmd) = borg::command(c) else { return false };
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
