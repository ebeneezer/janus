// SPDX-License-Identifier: GPL-3.0-or-later
//! Observe the path itself so editors can replace the file by rename.
use super::{Result, Server};
use std::{
	fs,
	path::PathBuf,
	time::{Duration, SystemTime},
};
pub(super) type Stamp = Option<(SystemTime, u64)>;
pub(super) fn stamp() -> Stamp {
	let path = std::env::var_os("JANUSD_CONFIG")
		.map(PathBuf::from)
		.unwrap_or_else(|| "/etc/janusd.toml".into());
	let m = fs::metadata(path).ok()?;
	Some((m.modified().ok()?, m.len()))
}

pub(super) async fn next(last: &mut Stamp) -> Result<Server> {
	loop {
		tokio::time::sleep(Duration::from_secs(1)).await;
		let seen = stamp();
		if *last == seen {
			continue;
		}
		tokio::time::sleep(Duration::from_millis(200)).await;
		if stamp() != seen {
			continue;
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
	if cfg.indexer.enabled {
		let path = crate::janus_catalog::credential("indexer")?;
		fs::read_to_string(path)?.trim().parse::<tokio_postgres::Config>()?;
	}
	Ok(())
}
