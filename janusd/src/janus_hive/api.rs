// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, State, Value, wire::valid_id};
use crate::janus_definition::Definition;
use axum::extract::{Path, Query};
use serde::Deserialize;
#[derive(Deserialize, Default)]
pub(super) struct Page {
	server: Option<String>,
	after: Option<String>,
}
pub(super) async fn list(State(h): State<Hub>, Query(q): Query<Page>) -> Result<Json<Value>, Code> {
	if h.links.is_empty() {
		return Ok(Json(serde_json::json!([])));
	}
	h.query(
		q.server.as_ref().unwrap_or(&h.primary),
		Call::Definitions {
			after: q.after.unwrap_or_default(),
		},
	)
	.await
}
pub(super) async fn one(
	State(h): State<Hub>,
	Query(q): Query<Page>,
	Path(id): Path<String>,
) -> Result<Json<Value>, Code> {
	let row = h
		.query(q.server.as_ref().unwrap_or(&h.primary), Call::Open { id })
		.await?;
	if row.is_null() {
		return Err(Code::NOT_FOUND);
	}
	Ok(row)
}
pub(super) async fn save(
	State(h): State<Hub>,
	Path(id): Path<String>,
	Json(task): Json<Definition>,
) -> Result<Code, Code> {
	let now = std::time::UNIX_EPOCH
		.elapsed()
		.map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
	if !valid_id(&id) || !task.valid(now.as_millis() as u64) {
		return Err(Code::BAD_REQUEST);
	}
	let _ = h.query(&task.server.clone(), Call::Save { id, task }).await?;
	Ok(Code::NO_CONTENT)
}
pub(super) async fn remove(State(h): State<Hub>, Query(q): Query<Page>, Path(id): Path<String>) -> Result<Code, Code> {
	let _ = h
		.query(q.server.as_ref().unwrap_or(&h.primary), Call::Remove { id })
		.await?;
	Ok(Code::NO_CONTENT)
}
