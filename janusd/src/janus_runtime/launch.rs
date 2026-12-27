// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Log, Result, Server, Telemetry, file, janus_host, prepare, serve};
#[cfg(target_os = "linux")]
mod install;
use std::net::TcpListener;
pub(super) type Initial = (String, TcpListener);

/// Start a provisioned server without issuing any grant.
pub(crate) async fn run(cli: Option<String>, stats: Telemetry, log: Log) -> Result<()> {
	serve(cli, stats, log, None).await
}

/// The installer starts a fresh server and reads the invitation through its private pipe.
#[cfg(target_os = "linux")]
pub(crate) async fn create(log: Log) -> Result<()> {
	let initial = install::provision()?;
	serve(None, Telemetry::new(false), log, Some(initial)).await
}

pub(super) async fn settings(stats: &Telemetry, log: &Log, initial: Option<&str>) -> Result<(file::Stamp, Server)> {
	let stamp = file::stamp();
	crate::configuration::borg::detect(Some(stats)).await;
	let cfg = Server::load()?;
	if let Some(raw) = initial
		&& Server::parse(raw)? != cfg
	{
		return Err("initial settings changed".into());
	}
	prepare(None, &cfg).await?;
	tokio::spawn(janus_host::maintenance());
	tokio::spawn(janus_host::worker());
	log.set(cfg.loglevel)?;
	Ok((stamp, cfg))
}

pub(super) fn publish(initial: Option<String>, cfg: &Server) -> Result<()> {
	janus_host::pairing::resume(cfg);
	use std::io::{Write, stdout};
	if let Some(raw) = initial {
		let key = crate::janus_hive::invite::make(cfg.clone(), Some(raw), None)?;
		let mut pipe = stdout().lock();
		writeln!(pipe, "{key}")?;
		pipe.flush()?;
	}
	Ok(())
}

pub(super) async fn bind(addr: &str, prior: Option<&TcpListener>, fresh: Option<TcpListener>) -> Result<TcpListener> {
	Ok(match (prior, fresh) {
		(Some(socket), _) => socket.try_clone()?,
		(_, Some(socket)) => socket,
		_ => tokio::net::TcpListener::bind(addr).await?.into_std()?,
	})
}
