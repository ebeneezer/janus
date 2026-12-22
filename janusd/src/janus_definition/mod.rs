// SPDX-License-Identifier: GPL-3.0-or-later
//! Client-only definitions. Saving never schedules or executes work.
mod model;
#[cfg(test)]
mod storage_tests;
#[cfg(test)]
mod tests;
mod validate;
mod write;
use axum::{
	Json, Router,
	extract::{Path, Query, State},
	routing::get,
};
use janusd::{
	janus_http::{ApiError, ListQuery},
	janus_kv::{Key, KvStore},
};
use serde_json::Value;
use std::sync::Arc;

type Store = Arc<dyn KvStore>;

pub(crate) fn routes(db: Store) -> Router {
	Router::new()
		.route("/api/client/definitions", get(list))
		.route(
			"/api/client/definitions/{id}",
			get(one).put(write::save).delete(write::remove),
		)
		.with_state(db)
}
fn key(prefix: &str, id: &str) -> Result<Key, ApiError> {
	if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
		return Err(ApiError::bad_request("Invalid definition ID."));
	}
	Key::from_parts(&[prefix, id]).map_err(failed)
}
fn failed<T>(_: T) -> ApiError {
	ApiError::internal("Unable to access task definitions.")
}
async fn one(State(db): State<Store>, Path(id): Path<String>) -> Result<Json<Value>, ApiError> {
	let bytes = db
		.get(&key("definition", &id)?)
		.await
		.map_err(failed)?
		.ok_or_else(|| ApiError::not_found("Definition not found."))?;
	serde_json::from_slice(&bytes).map(Json).map_err(failed)
}
async fn list(State(db): State<Store>, Query(q): Query<ListQuery>) -> Result<Json<Vec<Value>>, ApiError> {
	let after = q.after.map(|id| key("task-index", &id)).transpose()?;
	let prefix = Key::from_bytes(b"task-index/".to_vec());
	let rows = db.scan(&prefix, after.as_ref(), 50).await.map_err(failed)?;
	rows
		.iter()
		.map(|r| serde_json::from_slice(&r.value))
		.collect::<Result<_, _>>()
		.map(Json)
		.map_err(failed)
}
