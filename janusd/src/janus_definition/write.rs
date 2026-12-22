// SPDX-License-Identifier: GPL-3.0-or-later
use super::{ApiError, Json, Path, State, Store, failed, key, model::Definition};
use axum::http::StatusCode;
use janusd::janus_kv::BatchOp::{Delete, Put};
use std::time::UNIX_EPOCH;

pub(super) async fn save(
	State(db): State<Store>,
	Path(id): Path<String>,
	Json(task): Json<Definition>,
) -> Result<StatusCode, ApiError> {
	let ms = UNIX_EPOCH.elapsed().map_err(failed)?.as_millis() as u64;
	if !task.valid(ms) {
		return Err(ApiError::bad_request("Check the selection, paths and scheduled time."));
	}
	let value = serde_json::to_vec(&task).map_err(failed)?;
	let header = serde_json::to_vec(&task.header(&id)).map_err(failed)?;
	db.write_batch(vec![
		Put {
			key: key("definition", &id)?,
			value,
		},
		Put {
			key: key("task-index", &id)?,
			value: header,
		},
	])
	.await
	.map_err(failed)?;
	Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn remove(State(db): State<Store>, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
	db.write_batch(vec![
		Delete {
			key: key("definition", &id)?,
		},
		Delete {
			key: key("task-index", &id)?,
		},
	])
	.await
	.map_err(failed)?;
	Ok(StatusCode::NO_CONTENT)
}
