// SPDX-License-Identifier: GPL-3.0-or-later
use super::{database::Reader, devices::Counter};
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
type Config = (Server, Arc<Reader>);

pub(super) fn attach(app: Router, c: &Server) -> super::Result<Router> {
	if c.borg_version.as_deref() != Some("1") && c.borg_version.as_deref() != Some("2") {
		return Ok(app);
	}
	let db = Arc::new(Reader::new(c)?);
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
	let leases = super::pipe::leases(&items, &host).await?;
	let plan = db.plan(&items).await.map_err(|e| {
		if let Some(err) = e.downcast_ref::<tokio_postgres::Error>() {
			tracing::warn!(code=?err.code(),"restore plan query failed");
			return if err.code() == Some(&tokio_postgres::error::SqlState::QUERY_CANCELED) {
				Code::GATEWAY_TIMEOUT
			} else {
				Code::SERVICE_UNAVAILABLE
			};
		} else {
			tracing::warn!("restore plan unavailable");
			if e.is::<tokio::time::error::Elapsed>() {
				return Code::GATEWAY_TIMEOUT;
			}
			if e.is::<sqlx::Error>() {
				return Code::SERVICE_UNAVAILABLE;
			}
		}
		Code::CONFLICT
	})?;
	let groups: Vec<_> = plan
		.groups
		.into_iter()
		.map(|((repo, archive), rows)| (host.repositories[&repo].clone(), archive, rows))
		.collect();
	super::pipe::run(
		(groups, leases),
		host.borg_version.as_deref(),
		plan.count,
		plan.bytes,
		stats,
		peer,
	)
	.await
	.map_err(|_| Code::SERVICE_UNAVAILABLE)
}
