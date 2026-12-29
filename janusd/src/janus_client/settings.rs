// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, file, interval};
use crate::janus_catalog::backup::wire::Compression;
use axum::{Json, Router, extract::DefaultBodyLimit, http::StatusCode as Code, routing::get};
use tokio::task::spawn_blocking;

/// Snapshot the local transport setting once per job, independently of Borg.
pub(crate) fn stream_compression() -> Result<Compression, BoxError> {
	Ok(file::load()?.stream_compression.unwrap_or_default())
}

/// Mount both device settings behind the same client authorization.
pub(crate) fn attach(app: Router) -> Router {
	let route = get(read).put(save).layer(DefaultBodyLimit::max(64));
	interval::attach(app).route("/api/client/stream-compression", route)
}

async fn read() -> Result<Json<Compression>, Code> {
	spawn_blocking(stream_compression)
		.await
		.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
		.map(Json)
		.map_err(|_| Code::INTERNAL_SERVER_ERROR)
}

async fn save(Json(mode): Json<Compression>) -> Result<Json<Compression>, Code> {
	spawn_blocking(move || {
		let old = file::load().map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		let mut next = old.clone();
		next.stream_compression = Some(mode);
		file::store(&old, &next).map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		Ok(Json(mode))
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
