// SPDX-License-Identifier: GPL-3.0-or-later
//! Drain responses already in flight. Retired sessions cannot start new requests.
use crate::janus_catalog::{
	devices::{Counter, Devices},
	listener::Private,
};
use axum::{
	Router,
	extract::Request,
	http::StatusCode,
	middleware::{self, Next},
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;

pub(super) async fn run(
	socket: TcpListener,
	app: Router,
	tls: Option<TlsAcceptor>,
	devices: Arc<Devices>,
	stop: CancellationToken,
) -> std::io::Result<()> {
	let signal = stop.clone().cancelled_owned();
	let app = app
		.layer(axum::Extension(stop.clone()))
		.layer(middleware::from_fn(move |req: Request, next: Next| {
			let retired = stop.is_cancelled();
			async move {
				if retired {
					Err(StatusCode::SERVICE_UNAVAILABLE)
				} else {
					Ok(next.run(req).await)
				}
			}
		}));
	if let Some(acceptor) = tls {
		let listener = Private {
			socket,
			devices,
			acceptor,
		};
		axum::serve(listener, app.into_make_service_with_connect_info::<Counter>())
			.with_graceful_shutdown(signal)
			.await
	} else {
		axum::serve(socket, app).with_graceful_shutdown(signal).await
	}
}
