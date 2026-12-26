// SPDX-License-Identifier: GPL-3.0-or-later
//! Only authenticated client devices can edit the server they reached.
mod access;
mod check;
mod cleanup;
mod policy;
pub(crate) use access::access;
pub(crate) use policy::Policy;
mod create;
pub(crate) use create::{Retired, can_create, confirmation, maintenance, managed, process, prune, verify, worker};
mod disk;
pub(crate) mod member;
pub(crate) mod pairing;
pub(crate) use member::register;
mod edit;
mod format;
mod proxy;
mod save;
mod validate;
use crate::{configuration::Server, janus_catalog::devices::Counter};
use axum::{Json, Router, extract::ConnectInfo, http::StatusCode, routing::get};
use serde_json::{Value, json};
use std::sync::LazyLock;
use tokio::sync::watch;

pub(crate) use proxy::client;
type Result<T> = std::result::Result<T, &'static str>;
static ACTIVE: LazyLock<watch::Sender<Option<Server>>> = LazyLock::new(|| watch::channel(None).0);
pub(crate) fn activated(c: &Server) {
	crate::janus_hive::invite::invalidate();
	let old = ACTIVE.send_replace(Some(c.clone()));
	crate::janus_hive::notice::activated(c, old.as_ref());
}
pub(crate) fn server(app: Router) -> Router {
	settings(create::server(create::compact::server(check::server(app))))
}
pub(crate) fn settings(app: Router) -> Router {
	app.route(
		"/api/host",
		get(read).put(write).layer(axum::extract::DefaultBodyLimit::max(65536)),
	)
}
type Reply = std::result::Result<Json<Value>, StatusCode>;
fn reply(r: Result<Value>) -> Reply {
	Ok(Json(r.unwrap_or_else(|s| json!({"error":s}))))
}
async fn read(ConnectInfo(c): ConnectInfo<Counter>) -> Reply {
	if c.2 {
		return Err(StatusCode::FORBIDDEN);
	}
	reply(disk::File::load().map(|f| f.response()))
}
async fn write(ConnectInfo(c): ConnectInfo<Counter>, Json(data): Json<edit::Update>) -> Reply {
	if c.2 {
		return Err(StatusCode::FORBIDDEN);
	}
	reply(
		tokio::spawn(save::apply(data, c.1))
			.await
			.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
	)
}
