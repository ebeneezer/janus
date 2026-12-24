// SPDX-License-Identifier: GPL-3.0-or-later
//! Metadata-only preview. Dropping the request cancels the walk.
use super::{Arc, Meter, scan};
use axum::{Json, http::StatusCode as Code};
use std::sync::atomic::Ordering::Relaxed;
static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
struct Cancel(Arc<Meter>);
impl Drop for Cancel {
	fn drop(&mut self) {
		self.0.stop.store(true, Relaxed);
	}
}
pub(crate) async fn read(Json(paths): Json<Vec<String>>) -> Result<Json<String>, Code> {
	if paths.is_empty()
		|| paths.len() > 4096
		|| paths
			.iter()
			.any(|s| s.len() > 4096 || s.split('/').any(|x| matches!(x, "." | "..")))
	{
		return Err(Code::BAD_REQUEST);
	}
	let slot = SLOTS.try_acquire().map_err(|_| Code::TOO_MANY_REQUESTS)?;
	let guard = Cancel(Arc::default());
	let m = guard.0.clone();
	let count = tokio::task::spawn_blocking(move || {
		let result = scan::roots(paths).and_then(|paths| scan::Count::scan(&paths, &m));
		drop(slot);
		result
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
	.map_err(|_| Code::UNPROCESSABLE_ENTITY)?;
	Ok(Json(count.bytes.to_string()))
}
