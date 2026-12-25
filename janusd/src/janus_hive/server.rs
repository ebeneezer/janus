// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Arc, Call, Code, Json, Result, Router, State, Value, backend::Backend, definitions, forms, preferences, replication,
};
use crate::{configuration::Server, janus_catalog::devices::Counter};
use axum::{extract::ConnectInfo, routing::post};

pub(crate) fn attach(app: Router, cfg: &Server, workers: &mut tokio::task::JoinSet<()>) -> Result<Router> {
	let app = super::members::share(cfg, super::feed::attach(app));
	let db = Arc::new(Backend::new(cfg)?);
	workers.spawn(super::expiry::watch(db.clone()));
	replication::start(cfg, db.clone(), workers)?;
	let app = super::directory::share(cfg, app).route("/api/hive/invite", post(super::invite::issue));
	Ok(app.merge(Router::new().route("/api/hive/state", post(handle)).with_state(db)))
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
	let db = store.open().await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let (h, id) = (store.name.as_str(), peer.1.as_str());
	let result = match op {
		Call::Preferences | Call::Update { .. } | Call::Replicate { .. } => preferences::handle(&db, h, id, op).await,
		Call::Draft | Call::StoreDraft { .. } => forms::handle(&db, &store, id, op).await,
		_ => definitions::handle(&db, h, id, op).await,
	};
	drop(permit);
	drop(gate);
	result.map(Json).map_err(|e| {
		if let Some(db) = e.downcast_ref::<tokio_postgres::Error>() {
			tracing::warn!(sqlstate=?db.code(),"state persistence failed");
			Code::SERVICE_UNAVAILABLE
		} else {
			Code::BAD_REQUEST
		}
	})
}
