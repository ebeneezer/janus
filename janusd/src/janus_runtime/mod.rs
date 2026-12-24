// SPDX-License-Identifier: GPL-3.0-or-later
//! Server-only configuration lifecycle.
mod epoch;
mod file;
pub(crate) use file::check;
mod serve;
use crate::{Telemetry, configuration::Server, janus_index::Control, janus_log::Log, profile::Profile};
type Result<T> = std::result::Result<T, crate::BoxError>;

pub(crate) async fn run(cli: Option<String>, stats: Telemetry, log: Log) -> Result<()> {
	let mut stamp = file::stamp();
	crate::configuration::borg::detect(Some(&stats)).await;
	tokio::spawn(crate::janus_host::maintenance());
	tokio::spawn(crate::janus_host::worker());
	let mut cfg = Server::load()?;
	file::check(&cfg)?;
	log.set(cfg.loglevel)?;
	let bind = |c: &Server| {
		cli.clone()
			.or_else(|| c.bind.clone())
			.unwrap_or_else(|| crate::args::DEFAULT_BIND.into())
	};
	let mut index = Control::new();
	let profile = Profile::new(stats, index.report());
	let mut epoch = epoch::start(&cfg, bind(&cfg), &profile, None).await?;
	index.apply(None, &cfg, &profile.stats).await;
	crate::janus_host::activated(&cfg);
	tracing::info!(loglevel = crate::janus_log::level(), "server started");
	loop {
		let candidate = tokio::select! {
		_=&mut epoch.http=>return Err("server listener stopped".into()),
		data=file::next(&mut stamp)=>data
		};
		let update: Result<()> = async {
			let c = candidate?;
			file::check(&c)?;
			let mut same = cfg.clone();
			same.loglevel = c.loglevel;
			same.indexer = c.indexer.clone();
			if same != c {
				epoch = epoch::start(&c, bind(&c), &profile, Some(&epoch)).await?;
			}
			log.set(c.loglevel)?;
			index.apply(Some(&cfg), &c, &profile.stats).await;
			cfg = c;
			crate::janus_host::activated(&cfg);
			tracing::info!(
				loglevel = crate::janus_log::level(),
				indexer = cfg.indexer.enabled,
				interval = cfg.indexer.interval_seconds,
				"configuration applied"
			);
			Ok(())
		}
		.await;
		if let Err(e) = update {
			tracing::error!(reason=%e,"configuration rejected, keeping current settings");
		}
	}
}
