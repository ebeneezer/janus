// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Link, PATH, Router, Sessions, cookie};
use axum::{
	Extension,
	extract::{Request, State},
	http::{StatusCode as Status, header},
	middleware::{Next, from_fn_with_state},
	response::{IntoResponse, Response},
};
mod pair;
mod stream;

pub(super) fn attach(app: Router, auth: Sessions) -> Router {
	app.merge(pair::route(auth.clone()))
		.layer(from_fn_with_state(auth, check))
}

async fn check(
	State(auth): State<Sessions>,
	Extension(link): Extension<Link>,
	mut req: Request,
	next: Next,
) -> Response {
	let page = super::origin::entry::page(req.headers(), req.method(), req.uri().path());
	let name = super::origin::dns::name(link, req.headers()).await;
	let Some(scope) = link.scope(req.headers(), req.method(), page, name) else {
		return (Status::FORBIDDEN, "Use the configured Janus HTTP address.").into_response();
	};
	let mut expiry = None;
	let prior = if auth.prior.is_cancelled() {
		Default::default()
	} else {
		auth.prior.clone()
	};
	match req.uri().path() {
		"/" | "/index.html" | "/assets/janus-app-icon-256.png" => {}
		PATH
		| super::consent::PATH
		| super::first::PATH
		| super::setup::PATH
		| super::approval::REQUEST
		| super::approval::RESULT => {
			req.extensions_mut().insert(auth.clone());
			req.extensions_mut().insert(scope);
		}
		_ => {
			req.extensions_mut().insert(auth.clone());
			req.extensions_mut().insert(scope.clone());
			expiry = auth.check(req.headers(), &scope, link.local.port(), cookie::now());
			if expiry.is_none() && !auth.permitted(&scope, &req) {
				return (
					Status::UNAUTHORIZED,
					[(header::WWW_AUTHENTICATE, "Janus"), (header::CACHE_CONTROL, "no-store")],
				)
					.into_response();
			}
		}
	}
	let mut result = next.run(req).await;
	stream::headers(&mut result);
	if let Some(limit) = expiry {
		return stream::bound(result, limit, prior);
	}
	result
}
