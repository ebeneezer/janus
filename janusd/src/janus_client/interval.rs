// SPDX-License-Identifier: GPL-3.0-or-later
use super::file;
use axum::{Json, Router, extract::DefaultBodyLimit, http::StatusCode as Code, routing::get};

const RANGE: std::ops::RangeInclusive<u64> = 30..=86400;

/// Only the private Android message channel receives this route.
pub(crate) fn attach(app: Router) -> Router {
	let route = get(read).put(save).layer(DefaultBodyLimit::max(64));
	app.route("/api/client/update-interval", route)
}

async fn read() -> Result<Json<u64>, Code> {
	tokio::task::spawn_blocking(|| {
		let cfg = file::load().map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		let seconds = cfg.update_interval_seconds.unwrap_or(300);
		if !RANGE.contains(&seconds) {
			return Err(Code::INTERNAL_SERVER_ERROR);
		}
		Ok(Json(seconds))
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}

async fn save(Json(seconds): Json<u64>) -> Result<Json<u64>, Code> {
	if !RANGE.contains(&seconds) {
		return Err(Code::BAD_REQUEST);
	}
	tokio::task::spawn_blocking(move || {
		let old = file::load().map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		let mut next = old.clone();
		next.update_interval_seconds = Some(seconds);
		file::store(&old, &next).map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		Ok(Json(seconds))
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
