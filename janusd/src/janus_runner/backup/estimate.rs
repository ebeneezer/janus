// SPDX-License-Identifier: GPL-3.0-or-later
//! Metadata-only preview. Dropping the request cancels the walk.
mod catalog;
mod local;
use super::{Arc, Meter, scan};
use axum::{Json, http::StatusCode as Code};
pub(crate) use catalog::catalog;
use std::sync::atomic::Ordering::Relaxed;
static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
struct Cancel(Arc<Meter>);
impl Drop for Cancel {
	fn drop(&mut self) {
		self.0.stop.store(true, Relaxed);
	}
}
fn roots(paths: Vec<String>) -> Result<Vec<String>, Code> {
	if paths.is_empty()
		|| paths.len() > 4096
		|| paths
			.iter()
			.any(|s| s.len() > 4096 || s.contains('\0') || s.split('/').any(|x| matches!(x, "." | "..")))
	{
		return Err(Code::BAD_REQUEST);
	}
	scan::roots(paths).map_err(|_| Code::UNPROCESSABLE_ENTITY)
}
pub(crate) async fn read(Json(paths): Json<Vec<String>>) -> Result<impl axum::response::IntoResponse, Code> {
	let paths = roots(paths)?;
	let slot = SLOTS.try_acquire().map_err(|_| Code::TOO_MANY_REQUESTS)?;
	let guard = Cancel(Arc::default());
	let m = guard.0.clone();
	let count = tokio::task::spawn_blocking(move || {
		let result = local::scan(&paths, &m);
		drop(slot);
		result
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
	.map_err(|_| Code::UNPROCESSABLE_ENTITY)?;
	Ok((
		[("x-janus-unsupported", count.special.to_string())],
		Json(count.bytes.to_string()),
	))
}
