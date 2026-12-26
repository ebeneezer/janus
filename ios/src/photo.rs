// SPDX-License-Identifier: GPL-3.0-or-later
//! Accept one bounded frame from our own camera input. Never write a photo to disk.
use axum::{Json, Router, body::Bytes, extract::DefaultBodyLimit, http::StatusCode, routing::post};
use serde_json::{Value, json};

#[path = "../../android/src/photo/decode.rs"]
mod decode;
#[path = "../../android/src/photo/ticket.rs"]
mod ticket;

const LIMIT: usize = 2400;
pub(crate) fn attach(web: Router) -> Router {
	web.route(
		"/api/ios/invitation",
		post(read).layer(DefaultBodyLimit::max(LIMIT * LIMIT + 4)),
	)
}

async fn read(frame: Bytes) -> Result<Json<Value>, StatusCode> {
	let [a, b, c, d, ..] = *frame else {
		return Err(StatusCode::BAD_REQUEST);
	};
	let w = usize::from(u16::from_be_bytes([a, b]));
	let h = usize::from(u16::from_be_bytes([c, d]));
	if w.min(h) < 40 || w.max(h) > LIMIT || frame.len() != w * h + 4 {
		return Err(StatusCode::BAD_REQUEST);
	}
	static SCAN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
	let guard = SCAN.try_lock().map_err(|_| StatusCode::CONFLICT)?;
	tokio::task::spawn_blocking(move || {
		let result = match decode::decode(w, h, frame[4..].to_vec()) {
			Some(key) => ticket::preview(key).unwrap_or_else(|_| json!({"error":"Invalid Janus invitation."})),
			None => json!({"error":"Photograph one complete QR code, including its white border."}),
		};
		drop(guard);
		Json(result)
	})
	.await
	.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
