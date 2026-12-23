// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, State, Value};
use axum::extract::{Path, Query};
use serde::Deserialize;
#[derive(Deserialize, Default)]
pub(super) struct Page {
	server: Option<String>,
	after: Option<String>,
}
pub(super) async fn list(State(h): State<Hub>, Query(q): Query<Page>) -> Result<Json<Value>, Code> {
	if h.names().is_empty() {
		return Ok(Json(serde_json::json!([])));
	}
	h.query(
		q.server.as_ref().unwrap_or(&h.primary()),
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
		.query(q.server.as_ref().unwrap_or(&h.primary()), Call::Open { id })
		.await?;
	if row.is_null() {
		return Err(Code::NOT_FOUND);
	}
	Ok(row)
}
