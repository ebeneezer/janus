// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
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
