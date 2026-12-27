// SPDX-License-Identifier: GPL-3.0-or-later
use super::{super::session::Link, CancellationToken, Router, https};
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use tokio::{
	net::TcpStream,
	time::{Duration, timeout},
};

pub(super) async fn run(socket: TcpStream, link: Link, tls: https::Endpoint, app: Router, stop: CancellationToken) {
	if time::OffsetDateTime::now_utc().unix_timestamp() >= tls.until {
		return;
	}
	let Ok(Ok(stream)) = timeout(Duration::from_secs(8), tls.accept.accept(socket)).await else {
		return;
	};
	let (_, conn) = stream.get_ref();
	let app = match conn.server_name() {
		None => app,
		Some(sni) if link.allowed() && tls.accepts(sni, link.local).await => {
			app.layer(axum::Extension(std::sync::Arc::<str>::from(sni.to_ascii_lowercase())))
		}
		Some(_) => Router::new().fallback(|| async {
			(
				axum::http::StatusCode::MISDIRECTED_REQUEST,
				"Check the Janus HTTPS name and its DNS address.",
			)
		}),
	};
	let service = TowerToHyperService::new(app.layer(axum::Extension(link)));
	let mut builder = hyper::server::conn::http1::Builder::new();
	builder
		.timer(hyper_util::rt::TokioTimer::new())
		.header_read_timeout(Duration::from_secs(15));
	let conn = builder.serve_connection(TokioIo::new(stream), service);
	tokio::pin!(conn);
	tokio::select! {
	 _=&mut conn=>{}
	 _=stop.cancelled()=>{conn.as_mut().graceful_shutdown();let _=conn.await;}
	}
}
