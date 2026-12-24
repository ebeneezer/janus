// SPDX-License-Identifier: GPL-3.0-or-later
//! Signed, opaque Linux distribution. Only the mutual TLS listener includes this route.
mod packet;
#[path = "../../../packaging/update/platform.rs"]
pub(crate) mod platform;
mod storage;
#[cfg(all(
	target_os = "linux",
	target_arch = "x86_64",
	any(target_env = "gnu", target_env = "musl")
))]
#[path = "../../../packaging/update/run.rs"]
pub(crate) mod update;
use axum::{
	Router,
	body::Bytes,
	extract::{DefaultBodyLimit, State},
	http::StatusCode as Code,
	routing::get,
};
use std::{path::PathBuf, sync::Arc};
use storage::Store;

pub(crate) fn attach(app: Router, dir: Option<PathBuf>) -> Result<Router, super::BoxError> {
	let Some(dir) = dir else {
		let off = get(async || Code::NOT_FOUND).head(async || Code::NOT_IMPLEMENTED);
		return Ok(app.route("/api/release", off));
	};
	let store = Store::load(dir)?;
	let api = Router::new()
		.route("/api/release", get(download).put(upload))
		.layer(DefaultBodyLimit::max(32 * 1024 * 1024))
		.with_state(Arc::new(store));
	Ok(app.merge(api))
}

async fn download(State(store): State<Arc<Store>>) -> Result<([(&'static str, String); 1], Bytes), Code> {
	let (version, data) = store.read().ok_or(Code::NOT_FOUND)?;
	Ok(([("x-janus-release", version.to_string())], data))
}
async fn upload(State(store): State<Arc<Store>>, body: Bytes) -> Code {
	tokio::task::spawn_blocking(move || store.save(body))
		.await
		.unwrap_or(Code::INTERNAL_SERVER_ERROR)
}
