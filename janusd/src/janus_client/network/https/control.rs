// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{
	Json, Router,
	extract::{DefaultBodyLimit, State},
	http::StatusCode,
	routing::get,
};
use serde_json::{Value, json};
use tokio::sync::{Notify, watch};
mod apply;
mod download;
type Response = std::result::Result<Json<Value>, (StatusCode, Json<Value>)>;
#[derive(Clone, Default)]
pub(super) struct Report {
	pub provider: String,
	pub renew: i64,
	pub status: &'static str,
}

#[derive(Clone)]
struct Control {
	port: u16,
	live: Live,
	report: watch::Receiver<Report>,
	wake: Arc<Notify>,
}
pub(super) fn attach(app: Router, port: u16, live: Live, report: watch::Receiver<Report>, wake: Arc<Notify>) -> Router {
	let api = get(show).put(apply::save).layer(DefaultBodyLimit::max(8192));
	let state = Control {
		port,
		live,
		report,
		wake,
	};
	app.merge(
		Router::new()
			.route("/api/client/https", api)
			.route("/api/client/https/ca", get(download::get_root))
			.with_state(state),
	)
}

async fn show(State(c): State<Control>) -> Response {
	let old = file::load().map_err(|_| apply::error("Cannot load settings."))?;
	let info = c.report.borrow().clone();
	let active = c.live.borrow();
	let mut url = String::new();
	let mut expires = 0;
	if let Some(tls) = active.as_ref() {
		let name = &tls.name;
		let host = if name.contains(':') {
			format!("[{name}]")
		} else {
			name.to_string()
		};
		url = format!("https://{host}:{}/", c.port);
		expires = tls.until;
	}
	let mut value = apply::public(Settings::from(&old));
	value["provider"] = json!(info.provider);
	value["status"] = json!(info.status);
	value["renew"] = json!(info.renew);
	value["url"] = json!(url);
	value["expires"] = json!(expires);
	Ok(Json(value))
}
