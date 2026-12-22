// SPDX-License-Identifier: GPL-3.0-or-later
use super::devices;
use super::{Request, Result, database::Postgres, listener::Private, query::Catalog, tls};
use crate::configuration::Server;
use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use std::sync::Arc;
use tokio::net::TcpListener;

type Backend = (Arc<Server>, Arc<dyn Catalog>);
pub(crate) async fn serve(socket: TcpListener, app: Router, config: Arc<devices::Devices>) -> Result<()> {
	let devices = config;

	let listener = Private {
		socket,
		devices,
		acceptor: tls::server()?,
	};
	axum::serve(listener, app.into_make_service_with_connect_info::<devices::Counter>()).await?;
	Ok(())
}

pub(crate) fn api(app: Router, config: &Server, d: Arc<devices::Devices>) -> Result<Router> {
	let db: Backend = (Arc::new(config.clone()), Arc::new(Postgres::new()?));
	let api = Router::new().route("/api/catalog/read", post(read)).with_state(db);
	crate::janus_release::attach(app.merge(devices::routes(crate::janus_hive::attach(api, config)?, d)))
}
async fn read(
	axum::Extension(stats): axum::Extension<janusd::janus_telemetry::Telemetry>,
	State((host, db)): State<Backend>,
	Json(q): Json<Request>,
) -> std::result::Result<axum::response::Response, StatusCode> {
	if !q.valid() || q.server != host.name {
		return Err(StatusCode::BAD_REQUEST);
	}
	if matches!(q.view, super::View::Repositories) {
		return Ok(super::page::response(
			serde_json::json!({"borg_version":host.borg_version,"repositories":host.repositories.keys().collect::<Vec<_>>()}),
			stats,
		));
	}
	if !host.repositories.contains_key(&q.repo) {
		return Err(StatusCode::NOT_FOUND);
	}
	db.page(&q)
		.await
		.map(|data| super::page::response(data, stats))
		.map_err(|e| {
			if let Some(pg) = e.downcast_ref::<tokio_postgres::Error>() {
				tracing::warn!(sqlstate=?pg.code(),"failed to read catalog");
			} else {
				tracing::warn!("catalog unavailable or generation changed");
			}
			StatusCode::SERVICE_UNAVAILABLE
		})
}
