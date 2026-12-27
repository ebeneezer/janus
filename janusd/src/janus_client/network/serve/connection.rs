// SPDX-License-Identifier: GPL-3.0-or-later
use super::{super::session::Link, CancellationToken, Router};
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use tokio::{net::TcpStream, time::Duration};

pub(super) async fn run(socket: TcpStream, link: Link, app: Router, stop: CancellationToken) {
	let service = TowerToHyperService::new(app.layer(axum::Extension(link)));
	let mut builder = hyper::server::conn::http1::Builder::new();
	builder
		.timer(hyper_util::rt::TokioTimer::new())
		.header_read_timeout(Duration::from_secs(15));
	let conn = builder.serve_connection(TokioIo::new(socket), service);
	tokio::pin!(conn);
	tokio::select! {
	 _=&mut conn=>{}
	 _=stop.cancelled()=>{conn.as_mut().graceful_shutdown();let _=conn.await;}
	}
}
