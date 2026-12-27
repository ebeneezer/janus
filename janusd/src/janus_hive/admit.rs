// SPDX-License-Identifier: GPL-3.0-or-later
#[cfg(any(target_os = "android", test))]
mod expand;
use super::{Code, Hub, Json, Router, State};
use axum::routing::post;
use tokio::time::{Duration, timeout};
pub(super) fn attach(app: Router<Hub>) -> Router<Hub> {
	#[cfg(any(target_os = "android", test))]
	let app = app.route(
		"/api/client/servers",
		post(add_server).layer(axum::extract::DefaultBodyLimit::max(16384)),
	);
	let app = app.route("/api/client/browser/decide", post(super::browser::decide));
	app.route("/api/client/join", post(join))
		.route("/api/client/invite", post(invite))
}
async fn invite(State(h): State<Hub>, Json(name): Json<String>) -> Result<impl axum::response::IntoResponse, Code> {
	let p = h.peer(&name).ok_or(Code::NOT_FOUND)?;
	let key = timeout(
		Duration::from_secs(5),
		p.send(hyper::Request::post("/api/hive/invite"), vec![]),
	)
	.await
	.map_err(|_| Code::GATEWAY_TIMEOUT)?
	.map_err(|_| Code::BAD_GATEWAY)?;
	Ok(([("cache-control", "no-store")], Json(key)))
}
async fn join(State(h): State<Hub>, Json(key): Json<String>) -> Result<Code, Code> {
	if key.len() > 16384 {
		return Err(Code::BAD_REQUEST);
	}
	timeout(Duration::from_secs(12), super::join::enter(h, key))
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map_err(|_| Code::BAD_REQUEST)?;
	Ok(Code::NO_CONTENT)
}
#[cfg(any(target_os = "android", test))]
async fn add_server(State(h): State<Hub>, Json(key): Json<String>) -> Result<Json<String>, Code> {
	expand::server(h, key).await.map(Json)
}

#[cfg(all(test, target_os = "linux"))]
mod mobile;
