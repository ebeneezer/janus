// SPDX-License-Identifier: GPL-3.0-or-later
//! Close retired keep-alive connections and bound the lifetime of streaming responses.
use super::{CancellationToken, Router, TcpListener, Ui};
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use tokio::{
	task::JoinSet,
	time::{Duration, sleep},
};

impl Ui {
	pub(super) fn start(&mut self, app: &Router, stop: &mut CancellationToken) {
		stop.cancel();
		*stop = CancellationToken::new();
		for socket in self.sockets.drain(..) {
			tokio::spawn(run(socket, app.clone(), stop.clone()));
		}
	}
}

async fn run(socket: TcpListener, app: Router, stop: CancellationToken) {
	let mut connections = JoinSet::new();
	loop {
		tokio::select! {
			biased;
			_ = stop.cancelled() => break,
			Some(_) = connections.join_next() => {},
			client = socket.accept() => {
				let Ok((stream,_)) = client else {
					sleep(Duration::from_millis(100)).await;
					continue
				};
				let service = TowerToHyperService::new(app.clone());
				let signal = stop.clone();
				connections.spawn(async move {
					let conn = hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(stream), service);
					tokio::pin!(conn);
					tokio::select! {
						_ = signal.cancelled() => {
							conn.as_mut().graceful_shutdown();
							let _ = conn.await;
						}
						_ = &mut conn => {}
					}
				});
			}
		}
	}
	drop(socket);
	let _ = tokio::time::timeout(Duration::from_secs(1), connections.join_all()).await;
}
