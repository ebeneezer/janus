// SPDX-License-Identifier: GPL-3.0-or-later
//! Every registered repository is a destination. Only the server resolves paths.
mod ingest;
mod pipe;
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
	crate::janus_host::Policy,
	Arc<tokio::sync::Semaphore>,
);

fn targets(c: &Server) -> BTreeMap<String, (PathBuf, String)> {
	if c.borg_version.as_deref() != Some("1") {
		return BTreeMap::new();
	}
	c.repositories
		.iter()
		.map(|(name, path)| {
			let id = c
				.managed_ids
				.get(name)
				.cloned()
				.or_else(|| {
					std::fs::read_to_string(path.join("config"))
						.ok()?
						.lines()
						.find_map(|line| line.strip_prefix("id = ").map(str::to_owned))
				})
				.unwrap_or_default();
			(name.clone(), (path.clone(), id))
		})
		.collect()
}
pub(super) fn attach(app: Router, c: &Server, d: Arc<Devices>) -> Router {
	app.merge(
		Router::new()
			.route("/api/backup/{repo}", get(check).post(ingest::receive))
			.with_state((
				d,
				targets(c),
				c.backup.clone(),
				Arc::new(tokio::sync::Semaphore::new(c.backup.parallel as usize)),
			)),
	)
}
async fn check(State(cfg): State<Config>, Path(name): Path<String>) -> Result<Json<bool>, Code> {
	if !cfg.1.contains_key(&name) {
		Err(Code::NOT_FOUND)
	} else {
		Ok(Json(true))
	}
}
