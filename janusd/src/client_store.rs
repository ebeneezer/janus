// SPDX-License-Identifier: GPL-3.0-or-later
//! Client-local preferences and saved connections only.
use janusd::{
	janus_cfg::CfgStore,
	janus_http::{AppState, router, web::with_workspace},
	janus_kv::SqliteStore,
	janus_repo::RepoStore,
};
use std::{path::Path, sync::Arc};

pub(crate) fn open(path: Option<String>) -> Result<axum::Router, super::BoxError> {
	let path = match path {
		Some(v) => v,
		None => super::config_path::default_config_db()?,
	};
	let db = Path::new(&path);
	if let Some(parent) = db.parent() {
		std::fs::create_dir_all(parent)?;
	}
	let store = Arc::new(SqliteStore::open(db)?);
	let cfg = CfgStore::new(store.clone());
	let repo = RepoStore::new(store.clone());
	let local = std::env::var_os("JANUSD_PEERS").is_none();
	let factory = if local { router } else { janusd::janus_http::preferences };
	let app = factory(AppState {
		cfg: cfg.clone(),
		repo: repo.clone(),
	});
	super::janus_catalog::attach(with_workspace(app.merge(super::janus_definition::routes(store)), cfg))
}
