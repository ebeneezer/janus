// SPDX-License-Identifier: GPL-3.0-or-later
use super::{database::Postgres, devices::Counter};
use crate::{configuration::Server, janus_definition::Item};
use axum::{
	Extension, Json, Router,
	extract::{ConnectInfo, State},
	http::StatusCode as Code,
	response::Response,
	routing::post,
};
use janusd::janus_telemetry::Telemetry;
use std::sync::Arc;
type Config = (Server, Arc<Postgres>);

pub(super) fn attach(app: Router, c: &Server) -> super::Result<Router> {
	if c.borg_version.as_deref() != Some("1") || std::env::var("JANUSD_RESTORE").as_deref() != Ok("1") {
		return Ok(app);
	}
	let db = Arc::new(Postgres::new()?);
	Ok(app.merge(
		Router::new()
			.route("/api/restore", post(send))
			.with_state((c.clone(), db)),
	))
}
async fn send(
	State((host, db)): State<Config>,
	ConnectInfo(peer): ConnectInfo<Counter>,
	Extension(stats): Extension<Telemetry>,
	Json(items): Json<Vec<Item>>,
) -> Result<Response, Code> {
	if peer.2 || items.is_empty() || items.iter().any(|i| !host.repositories.contains_key(&i.repo)) {
		return Err(Code::BAD_REQUEST);
	}
	let leases = super::pipe::leases(&items)?;
	let plan = db.plan(&items).await.map_err(|e| {
		if let Some(err) = e.downcast_ref::<tokio_postgres::Error>() {
			tracing::warn!(code=?err.code(),"restore plan query failed");
			return if err.code() == Some(&tokio_postgres::error::SqlState::QUERY_CANCELED) {
				Code::GATEWAY_TIMEOUT
			} else {
				Code::SERVICE_UNAVAILABLE
			};
		} else {
			tracing::warn!(reason=%e,"restore plan unavailable");
		}
		Code::CONFLICT
	})?;
	let groups: Vec<_> = plan
		.groups
		.into_iter()
		.map(|((repo, archive), rows)| (host.repositories[&repo].clone(), archive, rows))
		.collect();
	super::pipe::run(
		(
			serde_json::to_vec(&groups).map_err(|_| Code::INTERNAL_SERVER_ERROR)?,
			leases,
		),
		plan.count,
		plan.bytes,
		stats,
		peer,
	)
	.await
	.map_err(|_| Code::SERVICE_UNAVAILABLE)
}
