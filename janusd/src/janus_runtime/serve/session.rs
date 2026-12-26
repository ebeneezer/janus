// SPDX-License-Identifier: GPL-3.0-or-later
//! Drain accepted requests during reconfiguration. Revocation stops the entire connection.
use crate::janus_catalog::devices::Counter;
use axum::{Router, extract::ConnectInfo};
use hyper::service::{Service, service_fn};
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use tokio::{net::TcpStream, time::Duration};
use tokio_rustls::server::TlsStream;
use tokio_util::sync::CancellationToken;

pub(super) async fn serve(
	stream: TlsStream<TcpStream>,
	app: Router,
	peer: Counter,
	stop: CancellationToken,
	revoked: CancellationToken,
) {
	if stop.is_cancelled() || revoked.is_cancelled() {
		return;
	}
	let service = TowerToHyperService::new(app);
	let bind = service_fn(move |mut req| {
		req.extensions_mut().insert(ConnectInfo(peer.clone()));
		service.call(req)
	});
	let connection = hyper::server::conn::http1::Builder::new()
		.timer(hyper_util::rt::TokioTimer::new())
		.header_read_timeout(Duration::from_secs(15))
		.serve_connection(TokioIo::new(stream), bind);
	tokio::pin!(connection);
	tokio::select! {
		biased;
		_ = revoked.cancelled() => {},
		_ = stop.cancelled() => {
			connection.as_mut().graceful_shutdown();
			tokio::select! {
				biased;
				_ = revoked.cancelled() => {},
				_ = connection => {}
			}
		}
		_ = &mut connection => {}
	}
}
