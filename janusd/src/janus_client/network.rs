// SPDX-License-Identifier: GPL-3.0-or-later
//! Switch the HTTP listeners without reinitializing the Hive or task runner.
use super::{BoxError, file};
use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

mod api;
mod bind;
mod change;
#[cfg(target_os = "macos")]
mod darwin;
mod serve;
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
	sockets: Vec<TcpListener>,
}

impl Ui {
	pub(super) async fn prepare(cfg: &file::Client, cli: Option<String>) -> Result<Self, BoxError> {
		let fixed = cli.is_some();
		let bind = cli.or_else(|| cfg.bind.clone());
		let addr = match &bind {
			Some(s) => Some(tokio::net::lookup_host(s).await?.next().ok_or("invalid bind")?),
			None => None,
		};
		if cfg.tailscale {
			bind::tailscale(addr).await?;
		}
		if !fixed && cfg.web_interfaces.is_some() && addr.is_some_and(|a| !a.ip().is_unspecified()) {
			return Err("conflicting web bindings".into());
		}
		let port = addr.map_or(8420, |a| a.port());
		let sockets = match (addr, &cfg.web_interfaces) {
			(Some(a), _) if fixed || cfg.tailscale || cfg.web_interfaces.is_none() => vec![bind::one(a, None)?],
			_ => bind::devices(port, cfg.web_interfaces.as_deref().unwrap_or_default())?,
		};
		Ok(Self {
			fixed,
			port: sockets[0].local_addr()?.port(),
			revision: change::revision()?,
			bind,
			tailscale: cfg.tailscale,
			names: cfg.web_interfaces.clone(),
			sockets,
		})
	}

	pub(super) async fn serve(mut self, app: Router) -> Result<(), BoxError> {
		let (app, mut requests) = api::attach(app);
		let mut stop = CancellationToken::new();
		self.start(&app, &mut stop);
		while let Some((change, reply)) = requests.recv().await {
			let result = self.apply(change, &app, &mut stop);
			let _ = reply.send(result);
		}
		Err("Web UI stopped".into())
	}
}
