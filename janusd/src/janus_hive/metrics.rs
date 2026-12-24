// SPDX-License-Identifier: GPL-3.0-or-later
//! Forward samples to the selected browser until either connection closes.
use super::{Hub, State, Value, wire_stream};
use axum::{
	extract::Path,
	response::{IntoResponse, Sse, sse::Event},
};

pub(super) async fn events(State(h): State<Hub>, Path(name): Path<String>) -> impl IntoResponse {
	let feed = async {
		let peer = h.peer(&name)?;
		wire_stream::open(&peer, "/api/hive/metrics").await.ok()
	};
	let events = futures_util::stream::unfold(feed.await, |state| async move {
		let (mut input, ping) = state?;
		let line = wire_stream::line(&mut input, 4194304).await.ok()?;
		let mut data: Value = serde_json::from_slice(&line).ok()?;
		data
			.as_object_mut()?
			.insert("ping_ms".into(), (ping.as_secs_f64() * 1000.0).into());
		let e = Event::default().json_data(data).ok()?;
		Some((Ok::<_, std::convert::Infallible>(e), Some((input, ping))))
	});
	Sse::new(events)
}
