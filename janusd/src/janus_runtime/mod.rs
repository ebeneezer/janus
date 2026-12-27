// SPDX-License-Identifier: GPL-3.0-or-later
mod epoch;
mod launch;
use crate::{janus_database::prepare, janus_host};
#[cfg(target_os = "linux")]
pub(crate) use launch::create;
pub(crate) use {file::check, launch::run};
mod file;
mod serve;
use crate::{Telemetry, configuration::Server, janus_index::Control, janus_log::Log, profile::Profile};
type Result<T> = std::result::Result<T, crate::BoxError>;

async fn serve(cli: Option<String>, stats: Telemetry, log: Log, initial: Option<launch::Initial>) -> Result<()> {
	let (raw, fresh) = initial.unzip();
	let (mut stamp, mut cfg) = launch::settings(&stats, &log, raw.as_deref()).await?;
	let bind = |c: &Server| c.listener(cli.as_deref());
	let mut index = Control::new();
	let profile = Profile::new(stats, index.report());
	let mut epoch = epoch::start(&cfg, bind(&cfg), &profile, None, fresh).await?;
	index.apply(None, &cfg, &profile.stats).await;
	janus_host::activated(&cfg);
	launch::publish(raw, &cfg)?;
	tracing::info!(loglevel = crate::janus_log::level(), "server started");
	loop {
		let next = tokio::select! {
		_=&mut epoch.http=>return Err("server listener stopped".into()),
		data=file::next(&mut stamp)=>data
		};
		let update: Result<()> = async {
			let c = janus_host::member::reconcile(&cfg, next?, &epoch.devices)?;
			prepare(Some(&cfg), &c).await?;
			let same = Server {
				loglevel: c.loglevel,
				indexer: c.indexer.clone(),
				web_ca: c.web_ca.clone(),
				pairing: c.pairing.clone(),
				..cfg.clone()
			};
			if same != c {
				epoch = epoch::start(&c, bind(&c), &profile, Some(&epoch), None).await?;
			}
			log.set(c.loglevel)?;
			index.apply(Some(&cfg), &c, &profile.stats).await;
			cfg = c;
			janus_host::activated(&cfg);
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
			tracing::error!(reason=%e,"settings rejected");
		}
	}
}
