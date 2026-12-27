// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::Router;
use control::Report;
use tokio::{
	sync::{Notify, watch},
	time::{Duration, sleep},
};
mod active;
mod enroll;
mod hive;
mod source;
use active::Running;

pub(in super::super) fn serve(
	addr: SocketAddr,
	bind: Option<String>,
	app: Router,
	hub: crate::janus_hive::Hub,
) -> (Router, Live) {
	let (tx, rx) = watch::channel(None);
	let (report, info) = watch::channel(Report::default());
	let wake = Arc::new(Notify::new());
	let app = control::attach(app, addr.port(), rx.clone(), info, wake.clone());
	tokio::spawn(async move {
		let mut running = Running {
			hub: hub.clone(),
			tx,
			report,
			current: None,
		};
		let mut changes = hub.revision.subscribe();
		let mut delay = 60;
		loop {
			let count = hub.names().len();
			let result = source::select(addr, bind.as_deref(), &mut running).await;
			if let Err(msg) = result {
				tracing::warn!(reason = msg, "Web certificate unavailable");
				running.report.send_modify(|info| info.status = msg);
				delay = if msg == hive::WAIT {
					5
				} else if msg == INVALID || msg == SAVE {
					60
				} else {
					(delay * 2).min(3600)
				};
			} else {
				delay = 60
			}
			tokio::select! {
						_=running.tx.closed()=>break,
						_=wake.notified()=>delay=60,
			_=changes.wait_for(|_|hub.names().len()!=count)=>delay=60,
						_=sleep(Duration::from_secs(delay))=>{}
					  }
		}
	});
	(app, rx)
}

fn now() -> i64 {
	time::OffsetDateTime::now_utc().unix_timestamp()
}
type Check<T> = std::result::Result<T, &'static str>;
const SAVE: &str = "Settings changed or could not be saved. Retrying.";
const INVALID: &str = "Check certificate, name, key, permissions and trust chain.";
