// SPDX-License-Identifier: GPL-3.0-or-later
//! Local bootstrap. Only this profile owns the browser and the device key.
use crate::{BoxError, Telemetry, janus_hive};
use axum::body::Bytes;
use janusd::janus_http::web;
use std::sync::OnceLock;
pub(crate) mod file;
pub(crate) static ROOTS: OnceLock<(String, String)> = OnceLock::new();
pub(crate) fn roots(backup: bool) -> String {
	if let Some((a, b)) = ROOTS.get() {
		return if backup { a } else { b }.clone();
	}
	String::new()
}
pub(crate) async fn serve(bind: Option<String>, stats: Telemetry) -> Result<(), BoxError> {
	let cfg = file::load()?;
	let addr = bind
		.or(cfg.bind.clone())
		.unwrap_or_else(|| crate::args::DEFAULT_BIND.into());
	if cfg.tailscale {
		let ip = tokio::process::Command::new("tailscale")
			.args(["ip", "-4"])
			.output()
			.await?;
		if !ip.status.success()
			|| addr.parse::<std::net::SocketAddr>()?.ip().to_string() != std::str::from_utf8(&ip.stdout)?.trim()
		{
			return Err("Tailscale address mismatch".into());
		}
	}
	let socket = tokio::net::TcpListener::bind(&addr).await?;
	let _ = ROOTS.set(cfg.roots());
	let app = janus_hive::client(stats.clone(), cfg).await?;
	let app = if let Some(dir) = std::env::var_os("JANUSD_WEB_ROOT") {
		web::with_web_root(app, std::path::Path::new(&dir))?
	} else {
		let page = include_bytes!(concat!(env!("OUT_DIR"), "/index"));
		if page.is_empty() {
			return Err("build the web UI first".into());
		}
		web::mount(
			app,
			Bytes::from_static(page),
			Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/icon"))),
		)
	};
	tracing::info!(%addr,"starting client");
	axum::serve(socket, stats.attach(app)).await?;
	Ok(())
}
