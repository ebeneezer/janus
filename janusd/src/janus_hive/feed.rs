// SPDX-License-Identifier: GPL-3.0-or-later
//! Push the current state immediately. A membership change requires fresh mTLS.
use super::Router;
use crate::configuration::Server;
use axum::{body::Body, routing::get};
use std::sync::LazyLock;
use tokio::{
	sync::watch,
	time::{Duration, timeout},
};

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Frame {
	pub name: String,
	pub series: Option<String>,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub browsers: Vec<super::Prompt>,
	#[serde(skip)]
	epoch: u64,
}
static LIVE: LazyLock<watch::Sender<Frame>> = LazyLock::new(|| watch::Sender::new(Frame::default()));

pub(super) fn publish(c: &Server, renew: bool) {
	LIVE.send_if_modified(|f| {
		if !renew && f.series == c.borg_version {
			return false;
		}
		f.epoch += u64::from(renew);
		f.name.clone_from(&c.name);
		f.series.clone_from(&c.borg_version);
		true
	});
}
pub(crate) fn attach(app: Router) -> Router {
	app.route("/api/hive/events", get(stream))
}
async fn stream() -> Body {
	let rx = LIVE.subscribe();
	let epoch = rx.borrow().epoch;
	let chunks = futures_util::stream::unfold((rx, true), move |(mut rx, first)| async move {
		let state = if first {
			true
		} else {
			match timeout(Duration::from_secs(20), rx.changed()).await {
				Ok(Ok(())) => true,
				Ok(Err(_)) => return None,
				Err(_) => false,
			}
		};
		let line = if state {
			let f = rx.borrow_and_update();
			if f.epoch != epoch {
				return None;
			}
			serde_json::to_string(&*f).ok()? + "\n"
		} else {
			"\n".into()
		};
		Some((Ok::<_, std::io::Error>(line), (rx, false)))
	});
	Body::from_stream(chunks)
}

pub(super) fn browsers(list: Vec<super::Prompt>) {
	LIVE.send_if_modified(|f| {
		if f.browsers == list {
			return false;
		}
		f.browsers = list;
		true
	});
}
