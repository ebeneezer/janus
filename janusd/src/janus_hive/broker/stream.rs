// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::body::Body;

/// Publish only locally owned, undecided requests over a replica connection.
pub(super) async fn list(State(b): State<Shared>, ConnectInfo(c): ConnectInfo<Counter>) -> Result<Body, Code> {
	if !c.2 {
		return Err(Code::FORBIDDEN);
	}
	let rx = b.own.subscribe();
	let chunks = futures_util::stream::unfold((rx, true), |(mut rx, first)| async move {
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
			let current = rx.borrow_and_update();
			let now = Instant::now();
			let rows: Vec<_> = current
				.as_ref()?
				.iter()
				.filter(|(_, end)| *end > now)
				.map(|(p, end)| (p, end.saturating_duration_since(now).as_millis() as u64))
				.collect();
			serde_json::to_string(&rows).ok()? + "\n"
		} else {
			"\n".into()
		};
		Some((Ok::<_, std::io::Error>(line), (rx, false)))
	});
	Ok(Body::from_stream(chunks))
}
