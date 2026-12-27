// SPDX-License-Identifier: GPL-3.0-or-later
pub(crate) mod expand;
use super::{Code, Hub, Json, Router, State};
use axum::routing::post;
use tokio::time::{Duration, timeout};
pub(super) fn attach(app: Router<Hub>) -> Router<Hub> {
	let app = app.route("/api/client/browser/decide", post(super::browser::decide));
	let app = crate::janus_client::web_grants(app);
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

pub(crate) use super::join::enter as install;

pub(crate) fn validate(key: &str) -> super::Result<()> {
	super::invite::Ticket::parse(key).map(|_| ())
}
pub(crate) async fn issue(h: Hub, name: &str) -> super::Result<String> {
	let peer = h.peer(name).ok_or("unknown issuer")?;
	let ticket = peer.send(hyper::Request::post("/api/hive/invite"), vec![]).await?;
	let text = ticket.as_str().ok_or("invalid invitation")?;
	validate(text)?;
	Ok(text.into())
}
