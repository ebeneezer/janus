// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server};
use crate::janus_catalog::devices;
pub(super) fn check(c: &Server, id: &str) -> Result<()> {
	if !(1..=86400).contains(&c.indexer.interval_seconds) {
		return Err("Interval must be 1–86400 seconds.");
	}
	if c.backup.compact_days > 0 || (c.backup.prune_interval_days > 0 && c.backup.prune_days > 0) {
		super::verify(c, false)?;
	}
	crate::janus_runtime::check(c).map_err(|_| "Database credential unavailable.")?;
	let devices = devices::load(c, None).map_err(|_| "Check names and installed device certificates.")?;
	if !devices.values().any(|d| d.id == id && !d.replica) {
		return Err("Keep the current client enrolled.");
	}
	Ok(())
}
