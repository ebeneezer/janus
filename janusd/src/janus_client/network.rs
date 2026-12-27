// SPDX-License-Identifier: GPL-3.0-or-later

use super::{BoxError, file};
use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

mod api;
mod bind;
mod change;
pub(super) mod https;
mod reach;
use reach::Reach;
mod serve;
#[cfg(target_os = "linux")]
pub(super) mod session;
#[cfg(test)]
mod tests;
mod view;

pub(super) struct Ui {
	fixed: bool,
	port: u16,
	revision: String,
	bind: Option<String>,
	tailscale: bool,
	names: Option<Vec<String>>,
	sockets: Vec<bind::Listener>,
	#[cfg(target_os = "linux")]
	sessions: session::Sessions,
}

impl Ui {
	pub(super) async fn prepare(cfg: &file::Client, cli: Option<String>) -> Result<Self, BoxError> {
		let fixed = cli.is_some();
		let bind = cli.or_else(|| cfg.bind.clone());
		let addr = bind::address(bind.as_deref()).await?;
		if cfg.tailscale {
			bind::tailscale(addr).await?;
		}
		if !fixed && cfg.web_interfaces.is_some() && addr.is_some_and(|a| !a.ip().is_unspecified()) {
			return Err("conflicting web bindings".into());
		}
		let sockets = bind::listeners(addr, cfg, fixed)?;
		Ok(Self {
			fixed,
			port: sockets[0].0.local_addr()?.port(),
			revision: change::revision()?,
			bind,
			tailscale: cfg.tailscale,
			names: cfg.web_interfaces.clone(),
			sockets,
			#[cfg(target_os = "linux")]
			sessions: session::Sessions::new(cfg)?,
		})
	}

	pub(super) async fn serve(mut self, app: Router, h: crate::janus_hive::Hub) -> Result<(), BoxError> {
		let (app, certs) = https::serve(self.sockets[0].0.local_addr()?, self.bind.clone(), app, h.clone());
		let (app, mut requests) = api::attach(app);
		#[cfg(target_os = "linux")]
		let app = self.sessions.protect(app, self.port, h, certs.clone())?;
		let mut stop = CancellationToken::new();
		self.start(&app, &mut stop, &certs);
		while let Some((change, reply)) = requests.recv().await {
			let result = self.apply(change, &app, &mut stop, &certs);
			let _ = reply.send(result);
		}
		Err("Web UI stopped".into())
	}
}
