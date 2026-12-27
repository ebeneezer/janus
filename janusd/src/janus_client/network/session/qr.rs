// SPDX-License-Identifier: GPL-3.0-or-later
//! Initial membership needs a valid invitation. Adding a server still needs a browser session.
use super::{Link, Sessions, cookie};
use crate::janus_hive::{Hub, admit};
use axum::{
	Extension, Router,
	body::to_bytes,
	extract::{Query, Request, State},
	http::{StatusCode as Code, header},
	response::{IntoResponse, Response},
	routing::post,
};
use std::time::Duration;
use tokio::time::timeout;
mod enrollment;
pub(super) use enrollment::{JOIN, READY};
mod frame;
mod image;
mod reader;
mod server;
pub(super) use image::read;
const FAILED: Code = Code::SERVICE_UNAVAILABLE;
const INVALID: Code = Code::UNPROCESSABLE_ENTITY;

pub(super) fn attach(app: Router<Hub>) -> Router<Hub> {
	app.route(
		READY,
		post(enrollment::status).layer(axum::extract::DefaultBodyLimit::max(32)),
	)
	.route(JOIN, post(join))
	.route(
		"/api/client/servers/qr",
		post(server::add)
			.get(server::status)
			.layer(Extension(server::Receipts::default())),
	)
}
async fn join(
	State(h): State<Hub>,
	Extension(auth): Extension<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	Query(size): Query<frame::Size>,
	req: Request,
) -> Result<Response, Code> {
	enrollment::check(&auth, &h)?;
	let key = frame::decode(size, req).await?;
	admit::validate(&key).map_err(|_| INVALID)?;
	let mut slot = auth.setup.try_lock().map_err(|_| Code::TOO_MANY_REQUESTS)?;
	enrollment::check(&auth, &h)?;
	timeout(Duration::from_secs(15), admit::install(h, key))
		.await
		.map_err(|_| FAILED)?
		.map_err(|_| FAILED)?;
	*slot = None;
	auth.activate()?;
	auth.prior.cancel();
	auth.paired(None)?;
	let fresh = auth.cookie(&scope, link.local.port(), cookie::now());
	Ok((Code::NO_CONTENT, [(header::SET_COOKIE, fresh)]).into_response())
}
