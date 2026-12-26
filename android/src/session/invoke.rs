// SPDX-License-Identifier: GPL-3.0-or-later
//! Relay HTTP results and Janus JSON server-sent events over one ordered channel.
use super::{Router, mpsc, requests::Call};
use axum::{
	body::{Body, to_bytes},
	http::StatusCode,
};
use futures_util::TryStreamExt;
use tokio::io::{AsyncBufReadExt, BufReader};
use tower::ServiceExt;
type Tx = mpsc::Sender<String>;

pub(super) async fn reply(tx: &Tx, id: u32, status: u16, data: &str) -> bool {
	tx.send(serde_json::json!([id, status, data]).to_string()).await.is_ok()
}

pub(super) async fn run(web: Router, call: Call, tx: Tx) -> u32 {
	let id = call.id;
	let request = match call.request() {
		Ok(request) => request,
		Err(code) => {
			reply(&tx, id, code.as_u16(), "").await;
			return id;
		}
	};
	let Ok(response) = web.oneshot(request).await;
	let status = response.status();
	if status == StatusCode::OK
		&& response
			.headers()
			.get("content-type")
			.is_some_and(|h| h == "text/event-stream")
	{
		events(response.into_body(), &tx, id).await;
		reply(&tx, id, 0, "").await;
	} else if let Ok(body) = to_bytes(response.into_body(), 32 * 1024 * 1024).await
		&& let Ok(text) = std::str::from_utf8(&body)
	{
		reply(&tx, id, status.as_u16(), text).await;
	} else {
		reply(&tx, id, 502, "").await;
	}
	id
}

async fn events(body: Body, tx: &Tx, id: u32) {
	let stream = body.into_data_stream().map_err(std::io::Error::other);
	let mut lines = BufReader::new(tokio_util::io::StreamReader::new(stream)).lines();
	while let Ok(Some(line)) = lines.next_line().await {
		if let Some(data) = line.strip_prefix("data:")
			&& !reply(tx, id, 1, data.trim_start()).await
		{
			break;
		}
	}
}
