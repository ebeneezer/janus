// SPDX-License-Identifier: GPL-3.0-or-later
//! Bound in-progress handshakes independently of long-running transfers.
mod session;
use crate::janus_catalog::{devices::Devices, listener::handshake};
use axum::{Router, serve::Listener};
use std::sync::Arc;
use tokio::{net::TcpListener, task::JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;

pub(super) async fn run(
	mut socket: TcpListener,
	app: Router,
	tls: Option<TlsAcceptor>,
	devices: Arc<Devices>,
	stop: CancellationToken,
) -> std::io::Result<()> {
	let app = app.layer(axum::Extension(stop.clone()));
	let Some(tls) = tls else {
		return axum::serve(socket, app)
			.with_graceful_shutdown(stop.cancelled_owned())
			.await;
	};
	let mut pending = JoinSet::new();
	loop {
		tokio::select! {
			biased;
			_ = stop.cancelled() => return Ok(()),
			Some(result) = pending.join_next() => {
				if let Ok(Some((stream, peer, revoked))) = result {
					tokio::spawn(session::serve(stream, app.clone(), peer, stop.clone(), revoked));
				}
			}
			(stream, _) = Listener::accept(&mut socket), if pending.len() < 64 => {
				pending.spawn(handshake(stream, tls.clone(), devices.clone()));
			}
		}
	}
}
