// SPDX-License-Identifier: GPL-3.0-or-later
//! Stream samples only while a dashboard is open and its credentials remain valid.
use super::{Profile, Router, get};
use axum::{Extension, body::Body, extract::State};
use futures_util::StreamExt;
use tokio::time::{Duration, MissedTickBehavior, interval};
use tokio_util::sync::CancellationToken;

pub(super) fn attach(app: Router, p: Profile) -> Router {
	app.merge(Router::new().route("/api/hive/metrics", get(send)).with_state(p))
}
async fn send(State(p): State<Profile>, Extension(stop): Extension<CancellationToken>) -> Body {
	let mut ticks = interval(Duration::from_secs(5));
	ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
	let chunks = futures_util::stream::unfold((p, ticks), |(p, mut ticks)| async move {
		ticks.tick().await;
		let sample = p.snapshot(true).to_string() + "\n";
		Some((Ok::<_, std::io::Error>(sample), (p, ticks)))
	});
	Body::from_stream(chunks.take_until(stop.cancelled_owned()))
}
