// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::first;
use super::{Extension, IntoResponse, Link, PATH, Response, Router, Sessions, State, Status, cookie, header};
use aws_lc_rs::constant_time::verify_slices_are_equal;
use axum::{extract::DefaultBodyLimit, routing::post};
use std::time::Duration;

pub(super) fn route(auth: Sessions) -> Router {
	Router::new()
		.route(PATH, post(pair))
		.route(first::PATH, post(initial))
		.layer(DefaultBodyLimit::max(64))
		.with_state(auth)
}

async fn initial(
	State(auth): State<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	headers: axum::http::HeaderMap,
	code: String,
) -> Result<Response, Status> {
	let origin = headers
		.get(header::ORIGIN)
		.and_then(|v| v.to_str().ok())
		.ok_or(Status::FORBIDDEN)?;
	auth.paired(Some((&code, origin)))?;
	Ok(grant(&auth, link, &scope))
}

async fn pair(
	State(auth): State<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	code: String,
) -> Result<Response, Status> {
	let mut ticket = auth.ticket.lock().map_err(|_| Status::SERVICE_UNAVAILABLE)?;
	let Some((created, value, recovery)) = ticket.as_ref() else {
		return Err(Status::UNAUTHORIZED);
	};
	if created.elapsed() >= Duration::from_secs(120)
		|| verify_slices_are_equal(value.as_bytes(), code.trim().as_bytes()).is_err()
	{
		return Err(Status::UNAUTHORIZED);
	}
	if *recovery {
		auth.paired(None)?;
	}
	*ticket = None;
	Ok(grant(&auth, link, &scope))
}
fn grant(auth: &Sessions, link: Link, scope: &str) -> Response {
	let value = auth.cookie(scope, link.local.port(), cookie::now());
	(Status::NO_CONTENT, [(header::SET_COOKIE, value)]).into_response()
}
