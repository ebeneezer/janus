// SPDX-License-Identifier: GPL-3.0-or-later
//! Explicitly pinned targets only. Never trust a path from the sending client.
mod ingest;
mod pipe;
use super::devices::{Counter, Devices};
use crate::configuration::Server;
use axum::{
	Json, Router,
	extract::{ConnectInfo, Path, State},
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

pub(crate) fn targets(c: &Server) -> BTreeMap<String, (PathBuf, String)> {
	if c.borg_version.as_deref() != Some("1") {
		return BTreeMap::new();
	}
	std::env::var("JANUSD_BACKUP_TARGETS")
		.unwrap_or_default()
		.split(',')
		.filter_map(|s| {
			let (name, id) = s.split_once('=')?;
			if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
				return None;
			}
			Some((name.to_owned(), (c.repositories.get(name)?.clone(), id.to_owned())))
		})
		.chain(crate::janus_host::managed(c))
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
async fn check(
	State(cfg): State<Config>,
	ConnectInfo(p): ConnectInfo<Counter>,
	Path(name): Path<String>,
) -> Result<Json<bool>, Code> {
	if p.2 || !cfg.1.contains_key(&name) {
		Err(Code::FORBIDDEN)
	} else {
		Ok(Json(true))
	}
}
