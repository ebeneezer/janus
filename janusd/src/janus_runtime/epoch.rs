// SPDX-License-Identifier: GPL-3.0-or-later
//! Replace the listener on activation.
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
	pub devices: Arc<Devices>,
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
pub(super) async fn start(
	c: &Server,
	addr: String,
	p: &Profile,
	old: Option<&Epoch>,
	fresh: Option<TcpListener>,
) -> Result<Epoch> {
	let devices = devices::load(c, old.map(|e| e.devices.as_ref()))?;
	let prior = old.filter(|e| e.addr == addr).map(|e| &e.socket);
	let socket = super::launch::bind(&addr, prior, fresh).await?;
	let listener = tokio::net::TcpListener::from_std(socket.try_clone()?)?;
	let secure = !listener.local_addr()?.ip().is_loopback()
		|| c.hive_founded.is_some()
		|| janus_catalog::secret::provisioned()
		|| !devices.is_empty()
		|| !c.revoked.is_empty()
		|| old.is_some_and(|e| e.secure);
	let tls = secure
		.then(|| janus_catalog::tls::server(&c.members, devices.is_empty()))
		.transpose()?;
	let mut workers = JoinSet::new();
	let app = Router::new().route("/api/health", get(async || Json(serde_json::json!({"status":"ok"}))));
	let app = if secure {
		janus_catalog::api(app, c, devices.clone(), &mut workers)?
	} else {
		app
	};
	let app = p.clone().attach(app, secure);
	if let Some(previous) = old {
		devices::retire(&previous.devices, &devices);
	}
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
