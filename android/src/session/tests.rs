// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{
	Json,
	body::Bytes,
	response::{Sse, sse::Event},
	routing::{get, post},
};
use serde_json::{Value, json};
use std::convert::Infallible;

#[tokio::test]
async fn interleave_requests_events_and_close() {
	let app = Router::new()
		.route(
			"/api/android/update",
			post(|Json(value): Json<Value>| async { Json(value) }),
		)
		.route(
			"/api/android/invitation",
			post(|bytes: Bytes| async move { bytes.len().to_string() }),
		)
		.route(
			"/api/client/peers/events",
			get(|| async {
				let data = Ok::<_, Infallible>(Event::default().data("snapshot"));
				Sse::new(futures_util::stream::iter([data]).chain(futures_util::stream::pending()))
			}),
		);
	use futures_util::StreamExt;
	let (calls, rx) = mpsc::channel(4);
	let (tx, mut replies) = mpsc::channel(4);
	let actor = tokio::spawn(serve(app, rx, tx));
	let requests = [
		(
			json!({"id":1,"path":"/api/client/peers/events"}),
			json!([1, 1, "snapshot"]),
		),
		(
			json!({"id":2,"path":"/api/android/update","method":"POST","body":"\"check\""}),
			json!([2, 200, "\"check\""]),
		),
		(
			json!({"id":3,"path":"/api/android/invitation","binary":true,"method":"POST","body":"AAH/"}),
			json!([3, 200, "3"]),
		),
		(
			json!({"id":4,"path":"/api/client/definitions/1","method":"PUT"}),
			json!([4, 501, ""]),
		),
	];
	for (call, reply) in requests {
		calls.send(call.to_string()).await.unwrap();
		let value = tokio::time::timeout(std::time::Duration::from_secs(2), replies.recv())
			.await
			.unwrap();
		assert_eq!(value, Some(reply.to_string()));
	}
	calls.send(json!({"id":1}).to_string()).await.unwrap();
	drop(calls);
	actor.await.unwrap();
	assert!(replies.recv().await.is_none());
}
