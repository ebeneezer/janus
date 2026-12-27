// SPDX-License-Identifier: GPL-3.0-or-later
//! The WebView submits a single, bounded, square luma frame over its private session.
use android_activity::AndroidApp;
use axum::{Json, Router, body::Bytes, http::StatusCode, routing::put};

mod compact;
mod decode;
pub(crate) mod import;
mod permission;
mod ticket;
pub(crate) use permission::{install, register};

pub(super) fn attach(web: Router, app: AndroidApp) -> Router {
	import::attach(web, app.clone()).route(
		"/api/android/invitation",
		put(move || async move { Json(permission::request(app).await) }).post(scan),
	)
}

async fn scan(data: Bytes) -> Result<Json<Option<String>>, StatusCode> {
	static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
	let side = data.len().isqrt();
	if !(160..=1280).contains(&side) || side * side != data.len() {
		return Err(StatusCode::BAD_REQUEST);
	}
	let guard = BUSY.try_lock().map_err(|_| StatusCode::CONFLICT)?;
	tokio::task::spawn_blocking(move || {
		let key = decode::decode(side, side, data.to_vec()).filter(|key| ticket::validate(key).is_ok());
		drop(guard);
		Json(key)
	})
	.await
	.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
