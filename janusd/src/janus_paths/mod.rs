// SPDX-License-Identifier: GPL-3.0-or-later
//! Local directory metadata for the client UI. No file reads or writes.
mod access;
mod listing;
mod target;
#[cfg(test)]
mod tests;

use axum::{
	Json,
	http::{StatusCode, header::CACHE_CONTROL},
	response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::env;
use tokio::sync::Semaphore;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
	backup: bool,
	#[serde(default)]
	plan: bool,
	path: String,
	#[serde(default)]
	filter: String,
	after: Option<(bool, String)>,
}

#[derive(Serialize)]
struct Item {
	name: String,
	file: bool,
	available: bool,
}
#[derive(Serialize, Default)]
struct Page {
	root: String,
	base: String,
	writable: bool,
	rows: Vec<Item>,
	next: Option<(bool, String)>,
	skipped: usize,
}

static SLOTS: Semaphore = Semaphore::const_new(4);

/// Only mounted in the client profile. Bound enumeration off the async runtime.
pub(crate) async fn read(Json(q): Json<Query>) -> Result<impl IntoResponse, StatusCode> {
	if q.filter.len() > 1024 || q.path.len() > 4096 || q.after.as_ref().is_some_and(|p| p.1.len() > 4096) {
		return Err(StatusCode::BAD_REQUEST);
	}
	let slot = SLOTS.try_acquire().map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
	let key = if q.backup {
		"JANUSD_BACKUP_ROOTS"
	} else {
		"JANUSD_RESTORE_ROOTS"
	};
	let roots = env::var(key).unwrap_or_default();
	let page = tokio::task::spawn_blocking(move || {
		let result = listing::list(q, &roots);
		drop(slot);
		result
	})
	.await
	.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
	.map_err(|_| StatusCode::FORBIDDEN)?;
	Ok(([(CACHE_CONTROL, "no-store")], Json(page)))
}
