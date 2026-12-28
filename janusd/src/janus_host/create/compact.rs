// SPDX-License-Identifier: GPL-3.0-or-later
//! Only a connected client may request manual compaction of a saved revision.
use super::super::{Counter, Reply, disk::File};
use super::{jobs, schedule, scope};
use crate::janus_hive::maintenance as db;
use axum::{Json, Router, extract::ConnectInfo, http::StatusCode as Code, routing::get};
use serde_json::{Value, json};
mod proxy;
pub(in crate::janus_host) use proxy::client;
pub(in crate::janus_host) fn server(app: Router) -> Router {
	app.route("/api/host/maintenance", get(read).post(start))
}
async fn read(ConnectInfo(c): ConnectInfo<Counter>) -> Reply {
	if c.2 {
		return Err(Code::FORBIDDEN);
	}
	let cfg = super::super::ACTIVE.borrow().clone().ok_or(Code::CONFLICT)?;
	let mut result = db::read(&cfg).await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	result["running"] = json!(jobs::LOCK.try_lock().is_err());
	Ok(Json(result))
}
async fn start(ConnectInfo(c): ConnectInfo<Counter>, Json(v): Json<Value>) -> Reply {
	if c.2 {
		return Err(Code::FORBIDDEN);
	}
	let activity = crate::janus_activity::begin().await;
	let guard = jobs::LOCK.try_lock().map_err(|_| Code::CONFLICT)?;
	let f = File::load().map_err(|_| Code::CONFLICT)?;
	if v["revision"] != f.revision || v["confirm"] != true || f.cfg.repositories.is_empty() {
		return Err(Code::CONFLICT);
	}
	scope::verify(&f.cfg, true).map_err(|_| Code::CONFLICT)?;
	db::read(&f.cfg).await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	tokio::spawn(async move {
		schedule::perform(&f.cfg, "compact", true).await;
		drop((guard, activity));
	});
	Ok(Json(json!({"queued":true})))
}
