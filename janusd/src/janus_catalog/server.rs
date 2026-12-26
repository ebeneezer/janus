// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Request, Result, database::Reader, devices, query::Catalog};
use crate::configuration::Server;
use axum::{Json, Router, extract::State, http::StatusCode as Code, routing::post};
use std::sync::Arc;

type Backend = (Arc<Server>, Arc<dyn Catalog>);
pub(crate) fn api(
	app: Router,
	config: &Server,
	d: Arc<devices::Devices>,
	workers: &mut tokio::task::JoinSet<()>,
) -> Result<Router> {
	if config.database.backend.is_none() {
		let api = crate::janus_host::settings(crate::janus_hive::attach(Router::new(), config, workers)?);
		return Ok(app.merge(devices::routes(api, d)));
	}
	let app = crate::janus_release::attach(super::export::attach(app, config)?, config.storage.release_dir.clone())?;
	let db: Backend = (Arc::new(config.clone()), Arc::new(Reader::new(config)?));
	let api = Router::new().route("/api/catalog/read", post(read)).with_state(db);
	let api = super::backup::attach(crate::janus_host::server(api), config, d.clone());
	Ok(app.merge(devices::routes(crate::janus_hive::attach(api, config, workers)?, d)))
}
async fn read(
	axum::Extension(stats): axum::Extension<janusd::janus_telemetry::Telemetry>,
	State((host, db)): State<Backend>,
	Json(q): Json<Request>,
) -> std::result::Result<axum::response::Response, Code> {
	if !q.valid() || q.server != host.name {
		return Err(Code::BAD_REQUEST);
	}
	if matches!(q.view, super::View::Repositories) {
		return Ok(super::page::response(
			super::inventory::list(&host, db.as_ref(), &q).await,
			stats,
		));
	}
	if !host.repositories.contains_key(&q.repo) {
		return Err(Code::NOT_FOUND);
	}
	db.page(&q)
		.await
		.map(|data| super::page::response(data, stats))
		.map_err(|e| {
			if let Some(pg) = e.downcast_ref::<tokio_postgres::Error>() {
				tracing::warn!(sqlstate=?pg.code(),"read failed");
			} else if e.is::<sqlx::Error>() {
				tracing::warn!("read failed");
			} else {
				tracing::warn!("catalog changed");
			}
			Code::SERVICE_UNAVAILABLE
		})
}
