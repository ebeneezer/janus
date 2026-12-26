// SPDX-License-Identifier: GPL-3.0-or-later
//! A server owns its state. Reconnect without withdrawing status during the grace period.
pub(crate) mod network;
use super::{Hub, Remote, Result, directory, feed::Frame, wire_stream};
use tokio::{
	sync::Notify,
	time::{Duration, sleep},
};

pub(super) async fn listen(h: Hub, name: String, p: Remote) {
	let refresh = Notify::new();
	let beat = Notify::new();
	let expiry = async {
		loop {
			if tokio::time::timeout(wire_stream::SILENCE, beat.notified())
				.await
				.is_err()
			{
				h.report(&name, None, false)
			}
		}
	};
	let receive = network::observe(|| async {
		let mut delay = 1;
		loop {
			let _ = follow(&h, &name, &p, &refresh, &beat, &mut delay).await;
			h.prompts(&name, Vec::new());
			sleep(Duration::from_secs(delay)).await;
			delay = (delay * 2).min(15);
		}
	});
	let discovery = async {
		loop {
			refresh.notified().await;
			let mut delay = 1;
			while !directory::discover(&h, &name).await.unwrap_or(false) {
				tokio::select! {_=sleep(Duration::from_secs(delay))=>{},_=refresh.notified()=>{}}
				delay = (delay * 2).min(15);
			}
		}
	};
	tokio::join!(receive, discovery, expiry);
}
async fn follow(h: &Hub, name: &str, p: &Remote, refresh: &Notify, beat: &Notify, delay: &mut u64) -> Result<()> {
	let (mut input, _) = wire_stream::open(p, "/api/hive/events").await?;
	let mut first = true;
	loop {
		let line = wire_stream::line(&mut input, 4096).await?;
		if line.len() == 1 && !first {
			beat.notify_one();
			continue;
		}
		let frame: Frame = serde_json::from_slice(&line)?;
		if frame.name != name || !matches!(frame.series.as_deref(), None | Some("1" | "2")) {
			return Err("server identity or series mismatch".into());
		}
		beat.notify_one();
		h.prompts(name, frame.browsers);
		h.exclusions(name, frame.exclusions);
		h.report(name, frame.series, first && cfg!(target_os = "android"));
		if first {
			refresh.notify_one();
			first = false;
			*delay = 1;
		}
	}
}
