// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Extension, IntoResponse, Link, PATH, Response, Router, Sessions, State, Status, cookie, header};
use aws_lc_rs::constant_time::verify_slices_are_equal;
use axum::{extract::DefaultBodyLimit, routing::post};
use std::time::Duration;

pub(super) fn route(auth: Sessions) -> Router {
	Router::new()
		.route(PATH, post(pair).layer(DefaultBodyLimit::max(64)))
		.with_state(auth)
}

async fn pair(
	State(auth): State<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	code: String,
) -> Response {
	let Ok(mut ticket) = auth.ticket.lock() else {
		return Status::SERVICE_UNAVAILABLE.into_response();
	};
	if !ticket.as_ref().is_some_and(|(created, value)| {
		created.elapsed() < Duration::from_secs(120)
			&& verify_slices_are_equal(value.as_bytes(), code.trim().as_bytes()).is_ok()
	}) {
		return Status::UNAUTHORIZED.into_response();
	}
	*ticket = None;
	let cookie = auth.cookie(&scope, link.local.port(), cookie::now());
	(Status::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response()
}
