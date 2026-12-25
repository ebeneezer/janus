// SPDX-License-Identifier: GPL-3.0-or-later
//! Build a new listener and routes before retiring the previous ones.
use super::{Profile, Result, Server};
use crate::janus_catalog::{
	self,
	devices::{self, Devices},
};
use axum::{Json, Router, routing::get};
use std::{net::TcpListener, sync::Arc};
use tokio::task::{JoinHandle, JoinSet};
use tokio_util::sync::CancellationToken;

pub(super) struct Epoch {
	addr: String,
	socket: TcpListener,
	devices: Arc<Devices>,
	secure: bool,
	stop: CancellationToken,
	workers: JoinSet<()>,
	pub http: JoinHandle<std::io::Result<()>>,
}
impl Drop for Epoch {
	fn drop(&mut self) {
		self.stop.cancel();
		self.workers.abort_all();
	}
}
pub(super) async fn start(c: &Server, addr: String, p: &Profile, old: Option<&Epoch>) -> Result<Epoch> {
	let devices = devices::load(c, old.map(|e| e.devices.as_ref()))?;
	let secure = !devices.is_empty() || old.is_some_and(|e| e.secure);
	#[cfg(target_os = "macos")]
	if !secure && !addr.parse::<std::net::SocketAddr>()?.ip().is_loopback() {
		return Err("Enroll a trusted peer before exposing the server.".into());
	}
	let tls = secure
		.then(|| janus_catalog::tls::server(&c.members, false))
		.transpose()?;
	let socket = match old.filter(|e| e.addr == addr) {
		Some(e) => e.socket.try_clone()?,
		None => tokio::net::TcpListener::bind(&addr).await?.into_std()?,
	};
	let listener = tokio::net::TcpListener::from_std(socket.try_clone()?)?;
	let mut workers = JoinSet::new();
	let app = Router::new().route("/api/health", get(async || Json(serde_json::json!({"status":"ok"}))));
	let app = if secure {
		janus_catalog::api(app, c, devices.clone(), &mut workers)?
	} else {
		app
	};
	let app = p.clone().attach(app, secure);
	let stop = CancellationToken::new();
	let http = tokio::spawn(super::serve::run(listener, app, tls, devices.clone(), stop.clone()));
	Ok(Epoch {
		addr,
		socket,
		devices,
		secure,
		stop,
		workers,
		http,
	})
}
