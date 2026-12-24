// SPDX-License-Identifier: GPL-3.0-or-later
//! Invoke the detected local series with an explicit target.
use super::{Result, Server, borg, prune, space};
use janusd::janus_borg::{BorgSeries, probe_version};
use std::{path::Path, process::Stdio};

pub(super) async fn execute(c: &Server, path: &Path, two: bool, compact: bool, manual: bool) -> Result<Option<u64>> {
	let before = if compact { space::used(path).await } else { None };
	let series = if two { BorgSeries::V2_0B } else { BorgSeries::V1_4 };
	probe_version("borg", series)
		.await
		.map_err(|_| "Borg version changed.")?;
	if Server::load().ok().as_ref() != Some(c) {
		return Err("Configuration changed.");
	}
	let mut cmd = if !two && compact {
		let mut cmd = tokio::process::Command::new("borg");
		cmd.kill_on_drop(true);
		cmd
	} else {
		borg::command(c)?
	};
	cmd.arg(if compact { "compact" } else { "prune" })
		.arg("--umask=0007")
		.arg(format!("--lock-wait={}", c.backup.lock_seconds));
	if compact {
		if manual {
			cmd.arg("--threshold=0");
		}
	} else {
		cmd.args(prune::rules(two, c.backup.prune_days)?);
	}
	if two {
		cmd.arg("--repo");
	}
	let ok = cmd
		.arg(path)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.await
		.is_ok_and(|s| s.success());
	if !ok {
		return Err("Busy or Borg failed.");
	}
	Ok(if let Some(b) = before {
		space::used(path).await.map(|a| b.saturating_sub(a))
	} else {
		None
	})
}
