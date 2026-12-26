// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, Call, Code, Json, Result, Router, State, Value, backend::Backend, replication};
use crate::{configuration::Server, janus_catalog::devices::Counter};
use axum::{extract::ConnectInfo, routing::post};

/// Hive routes.
pub(crate) fn attach(app: Router, cfg: &Server, workers: &mut tokio::task::JoinSet<()>) -> Result<Router> {
	let app = super::members::share(cfg, super::feed::attach(app));
	if cfg.database.backend.is_none() {
		replication::start(cfg, None, workers)?;
		let app = app.route("/api/hive/changes", axum::routing::get(super::notice::changes));
		return super::broker::attach(app, cfg, workers);
	}
	let db = Arc::new(Backend::new(cfg)?);
	workers.spawn(super::expiry::watch(db.clone()));
	replication::start(cfg, Some(db.clone()), workers)?;
	let app = super::directory::share(cfg, app).route("/api/hive/invite", post(super::invite::issue));
	let app = app.merge(Router::new().route("/api/hive/state", post(handle)).with_state(db));
	super::broker::attach(app, cfg, workers)
}

async fn handle(
	ConnectInfo(peer): ConnectInfo<Counter>,
	State(store): State<Arc<Backend>>,
	Json(op): Json<Call>,
) -> std::result::Result<Json<Value>, Code> {
	if peer.2 != matches!(op, Call::Replicate { .. }) {
		return Err(Code::FORBIDDEN);
	}
	let gate = crate::janus_database::CHANGE
		.try_read()
		.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let permit = store.permits.try_acquire().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let mut db = store.open().await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let result = db.handle(&store, peer.1.as_str(), op).await;
	drop(permit);
	drop(gate);
	result.map(Json).map_err(|e| {
		if let Some(db) = e.downcast_ref::<tokio_postgres::Error>() {
			tracing::warn!(sqlstate=?db.code(),"state persistence failed");
			Code::SERVICE_UNAVAILABLE
		} else if e.is::<sqlx::Error>() {
			tracing::warn!("state persistence failed");
			Code::SERVICE_UNAVAILABLE
		} else {
			Code::BAD_REQUEST
		}
	})
}
