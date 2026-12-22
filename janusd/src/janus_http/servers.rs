// SPDX-License-Identifier: GPL-3.0-or-later

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;

use super::{ApiError, AppState, ListQuery};
use crate::janus_repo::Server;

pub(super) async fn list(
	State(state): State<AppState>,
	Query(q): Query<ListQuery>,
) -> Result<Json<Vec<Server>>, ApiError> {
	let limit = q.limit.unwrap_or(100);
	if !(1..=1000).contains(&limit) {
		return Err(ApiError::bad_request("limit must be between 1 and 1000"));
	}
	Ok(Json(state.repo.servers(q.after.as_deref(), limit).await?))
}

pub(super) async fn get(State(state): State<AppState>, Path(name): Path<String>) -> Result<Json<Server>, ApiError> {
	state
		.repo
		.server(&name)
		.await?
		.map(Json)
		.ok_or_else(|| ApiError::not_found("unknown server"))
}

pub(super) async fn put(
	State(state): State<AppState>,
	Path(name): Path<String>,
	Json(s): Json<Server>,
) -> Result<StatusCode, ApiError> {
	state.repo.put_server(&name, &s).await?;
	Ok(StatusCode::NO_CONTENT)
}
