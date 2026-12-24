// SPDX-License-Identifier: GPL-3.0-or-later
use super::{ACTIVE, Result, Server, Value, disk::File, edit::Update};
use std::net::SocketAddr;
use tokio::{
	sync::Mutex,
	time::{Duration, timeout},
};
pub(super) static WRITER: Mutex<()> = Mutex::const_new(());
pub(super) async fn apply(data: Update, id: String) -> Result<Value> {
	let guard = WRITER.lock().await;
	let file = File::load()?;
	if file.revision != data.revision {
		return Err("Settings changed. Reload before saving.");
	}
	let text = data.host.render(&file.raw, &file.cfg)?;
	let next = Server::parse(&text).map_err(|_| "Check the name, interval and log level.")?;
	if next == file.cfg && text == file.raw {
		return Ok(file.response());
	}
	if next.bind != file.cfg.bind {
		let addr = next
			.bind
			.as_ref()
			.and_then(|s| s.parse::<SocketAddr>().ok())
			.filter(|a| a.port() != 0 && !a.ip().is_unspecified())
			.ok_or("Enter a specific IP and port.")?;
		std::net::TcpListener::bind(addr).map_err(|_| "Address unavailable.")?;
	}
	super::validate::check(&next, &id)?;
	if next.backup.compact_days > 0 || next.backup.prune_interval_days > 0 {
		crate::janus_hive::maintenance::read(&next)
			.await
			.map_err(|_| "Check maintenance schema.")?;
	}
	let result = install(&file, &text, next).await;
	drop(guard);
	result
}
pub(super) async fn install(file: &File, text: &str, next: Server) -> Result<Value> {
	let mut active = ACTIVE.subscribe();
	file
		.replace(&file.raw, text)
		.map_err(|_| "Cannot replace server file. Reload.")?;
	if !matches!(
		timeout(Duration::from_secs(5), active.wait_for(|v| v.as_ref() == Some(&next))).await,
		Ok(Ok(_))
	) {
		file
			.replace(text, &file.raw)
			.map_err(|_| "Reload failed. Check the server file.")?;
		return Err("Server rejected settings. Original file restored.");
	}
	Ok(File::load()?.response())
}
