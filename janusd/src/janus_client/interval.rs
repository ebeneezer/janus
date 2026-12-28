// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, file};
use axum::{Json, Router, extract::DefaultBodyLimit, http::StatusCode as Code, routing::get};
use std::sync::LazyLock;
use tokio::sync::watch;

const DEFAULT: u64 = 300;
const RANGE: std::ops::RangeInclusive<u64> = 30..=86400;
pub(super) static SECONDS: LazyLock<watch::Sender<u64>> = LazyLock::new(|| watch::channel(DEFAULT).0);

/// Initialize at startup and publish changes under the TOML writer lock.
pub(super) fn restore(cfg: &file::Client) -> Result<(), BoxError> {
	let seconds = cfg.update_interval_seconds.unwrap_or(DEFAULT);
	if !RANGE.contains(&seconds) {
		return Err("update_interval_seconds must be between 30 and 86400".into());
	}
	SECONDS.send_if_modified(|current| std::mem::replace(current, seconds) != seconds);
	Ok(())
}

/// Protected together with the other client routes by the browser session.
pub(super) fn attach(app: Router) -> Router {
	let route = get(read).put(save).layer(DefaultBodyLimit::max(64));
	app.route("/api/client/update-interval", route)
}

async fn read() -> Json<u64> {
	Json(*SECONDS.borrow())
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
