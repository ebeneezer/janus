// SPDX-License-Identifier: GPL-3.0-or-later
//! Observe the path itself so editors can replace the file by rename.
use super::{Result, Server};
use std::{
	fs,
	path::PathBuf,
	time::{Duration, SystemTime},
};
pub(super) type Stamp = (Option<(SystemTime, u64)>, Option<(u64, u64, SystemTime)>);
fn executable() -> Option<(u64, u64, SystemTime)> {
	use std::os::unix::fs::MetadataExt;
	std::env::split_paths(&std::env::var_os("PATH")?).find_map(|dir| {
		let m = fs::metadata(dir.join("borg")).ok()?;
		if !m.is_file() || m.mode() & 0o111 == 0 {
			return None;
		}
		Some((m.dev(), m.ino(), m.modified().ok()?))
	})
}
pub(super) fn stamp() -> Stamp {
	(settings(), executable())
}
fn settings() -> Option<(SystemTime, u64)> {
	let path = std::env::var_os("JANUSD_CONFIG")
		.map(PathBuf::from)
		.unwrap_or_else(|| "/etc/janusd.toml".into());
	let m = fs::metadata(path).ok()?;
	Some((m.modified().ok()?, m.len()))
}

pub(super) async fn next(last: &mut Stamp) -> Result<Server> {
	let mut probed = tokio::time::Instant::now();
	loop {
		tokio::time::sleep(Duration::from_secs(1)).await;
		let seen = stamp();
		if *last == seen && probed.elapsed() < Duration::from_secs(900) {
			continue;
		}
		tokio::time::sleep(Duration::from_millis(200)).await;
		if stamp() != seen {
			continue;
		}
		if seen.1 != last.1 || probed.elapsed() >= Duration::from_secs(900) {
			let before = crate::configuration::borg::series();
			crate::configuration::borg::detect(None).await;
			probed = tokio::time::Instant::now();
			if *last == seen && before == crate::configuration::borg::series() {
				continue;
			}
		}
		let cfg = Server::load();
		if stamp() != seen {
			continue;
		}
		*last = seen;
		let cfg = cfg?;
		if cfg.name.is_empty() {
			return Err("missing configuration file".into());
		}
		return Ok(cfg);
	}
}

pub(crate) fn check(cfg: &Server) -> Result<()> {
	if cfg.indexer.enabled && !cfg.database.portable() {
		cfg.database.connection(&cfg.database.catalog)?;
	}
	Ok(())
}
