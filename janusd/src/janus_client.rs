// SPDX-License-Identifier: GPL-3.0-or-later
//! Local bootstrap. Only this profile owns the browser and the device key.
use crate::{BoxError, Telemetry, janus_hive};
use axum::body::Bytes;
use janusd::janus_http::web;
use std::{env, sync::OnceLock};
pub(crate) mod file;
mod network;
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
	let network = network::Ui::prepare(&cfg, bind).await?;
	let _ = ROOTS.set(cfg.roots());
	let (app, hub) = janus_hive::client(stats.clone(), cfg).await?;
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

impl file::Client {
	fn normalize(mut self) -> Self {
		if self.bind.is_none() && self.web_interfaces.is_none() && !self.tailscale {
			self.bind = Some(crate::args::DEFAULT_BIND.into());
		}
		self
	}

	fn roots(&self) -> (String, String) {
		let root = |v: &Option<String>, key| v.clone().or_else(|| env::var(key).ok()).unwrap_or_default();
		(
			root(&self.backup_roots, "JANUSD_BACKUP_ROOTS"),
			root(&self.restore_roots, "JANUSD_RESTORE_ROOTS"),
		)
	}
}
