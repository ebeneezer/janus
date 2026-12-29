// SPDX-License-Identifier: GPL-3.0-or-later
//! Local bootstrap. Only this profile owns the browser and the device key.
use crate::{BoxError, Telemetry, janus_hive};
use axum::body::Bytes;
use janusd::janus_http::web;
use std::{env, sync::OnceLock};
pub(crate) mod file;
mod interval;
mod network;
mod settings;
pub(crate) use settings::stream_compression;
/// Subscribe to the effective update interval for this device.
pub(crate) fn update_interval() -> tokio::sync::watch::Receiver<u64> {
	interval::SECONDS.subscribe()
}
#[cfg(target_os = "linux")]
pub(crate) use network::session::{command, web_grants};
#[cfg(not(target_os = "linux"))]
pub(crate) fn web_grants(app: axum::Router<janus_hive::Hub>) -> axum::Router<janus_hive::Hub> {
	app
}
pub(crate) static ROOTS: OnceLock<(String, String)> = OnceLock::new();
pub(crate) fn roots(backup: bool) -> String {
	if let Some((a, b)) = ROOTS.get() {
		return if backup { a } else { b }.clone();
	}
	String::new()
}
pub(crate) async fn serve(bind: Option<String>, stats: Telemetry) -> Result<(), BoxError> {
	let cfg = file::load()?;
	interval::restore(&cfg)?;
	#[cfg(all(
		target_os = "linux",
		target_arch = "x86_64",
		any(target_env = "gnu", target_env = "musl")
	))]
	crate::janus_release::schedule(update_interval());
	let network = network::Ui::prepare(&cfg, bind).await?;
	let _ = ROOTS.set(cfg.roots());
	let (app, hub) = janus_hive::client(stats.clone(), cfg).await?;
	let app = settings::attach(app);
	let app = if let Some(dir) = env::var_os("JANUSD_WEB_ROOT") {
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
	network.serve(stats.attach(app), hub).await
}
