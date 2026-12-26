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
	let Some(scope) = link.scope(req.headers(), req.method(), page) else {
		if page && let Some(addr) = link.target(req.headers()).await {
			return (
				[(header::CACHE_CONTROL, "no-store")],
				axum::response::Redirect::to(&format!("http://{addr}/")),
			)
				.into_response();
		}
		return (
			Status::FORBIDDEN,
			"Open Janus locally, through an SSH tunnel or on the selected Tailscale interface.",
		)
			.into_response();
	};
	let mut expiry = None;
	match req.uri().path() {
		"/" | "/index.html" | "/assets/janus-app-icon-256.png" => {}
		PATH | super::approval::REQUEST | super::approval::RESULT => {
			req.extensions_mut().insert(auth.clone());
			req.extensions_mut().insert(scope);
		}
		_ => {
			expiry = auth.check(req.headers(), &scope, link.local.port(), cookie::now());
			if expiry.is_none() {
				return (
					Status::UNAUTHORIZED,
					[(header::WWW_AUTHENTICATE, "Janus"), (header::CACHE_CONTROL, "no-store")],
				)
					.into_response();
			}
		}
	}
	let mut result = next.run(req).await;
	let h = result.headers_mut();
	h.insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
	h.insert(header::X_FRAME_OPTIONS, header::HeaderValue::from_static("DENY"));
	if let Some(limit) = expiry {
		return stream::bound(result, limit);
	}
	result
}
