// SPDX-License-Identifier: GPL-3.0-or-later
//! Every registered repository is a destination. Only the server resolves paths.
mod admission;
pub(crate) use admission::writing;
mod ingest;
mod pipe;
mod series;
mod sizes;
/// Shared integrity checks for streamed backups.
pub(crate) mod wire;
use super::devices::{Counter, Devices};
use crate::configuration::Server;
use axum::{
	Json, Router,
	extract::{Path, State},
	http::StatusCode as Code,
	routing::get,
};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};
type Config = (
	Arc<Devices>,
	BTreeMap<String, (PathBuf, String)>,
	Arc<Server>,
	Arc<tokio::sync::Semaphore>,
);

fn targets(c: &Server) -> BTreeMap<String, (PathBuf, String)> {
	if !matches!(c.borg_version.as_deref(), Some("1" | "2")) {
		return BTreeMap::new();
	}
	c.repositories
		.iter()
		.map(|(name, path)| {
			let id = c
				.repository_ids
				.get(name)
				.cloned()
				.or_else(|| super::archive::id(path, c.borg_version.as_deref() == Some("2")))
				.unwrap_or_default();
			(name.clone(), (path.clone(), id))
		})
		.collect()
}
pub(super) fn attach(app: Router, c: &Server, d: Arc<Devices>) -> Router {
	app.merge(
		Router::new()
			.route("/api/backup/{repo}", get(check).post(ingest::receive))
			.route("/api/catalog/backup-size", axum::routing::post(sizes::read))
			.with_state((
				d,
				targets(c),
				Arc::new(c.clone()),
				Arc::new(tokio::sync::Semaphore::new(c.backup.parallel as usize)),
			)),
	)
}
async fn check(State(cfg): State<Config>, Path(name): Path<String>) -> Result<Json<&'static str>, Code> {
	if !cfg.1.contains_key(&name) {
		Err(Code::NOT_FOUND)
	} else {
		Ok(Json(wire::offer(cfg.2.borg_version.as_deref() == Some("2"))))
	}
}

/// Validate the registered repository before opening it in place.
pub(crate) fn pinned(c: &Server, name: &str, path: &std::path::Path) -> bool {
	c.repository_ids
		.get(name)
		.is_some_and(|pin| super::archive::id(path, c.borg_version.as_deref() == Some("2")).as_ref() == Some(pin))
}
