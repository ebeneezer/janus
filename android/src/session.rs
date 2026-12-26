// SPDX-License-Identifier: GPL-3.0-or-later
//! A loopback port alone does not identify this WebView.
use axum::{
	Router,
	extract::Request,
	http::StatusCode,
	middleware::{self, Next},
	response::Response,
};

pub(crate) fn protect(app: Router, host: String, token: String) -> Router {
	let state = (host, token);
	app.layer(middleware::from_fn_with_state(state, check))
}

async fn check(
	axum::extract::State((host, token)): axum::extract::State<(String, String)>,
	req: Request,
	next: Next,
) -> Result<Response, StatusCode> {
	let h = req.headers();
	let cookie = format!("janus={token}");
	let bootstrap = req.uri().path() == "/" && h.get("x-janus-start").is_some_and(|v| v == token.as_str());
	let valid = h.get("cookie").is_some_and(|v| v == cookie.as_str());
	if !h.get("host").is_some_and(|v| v == host.as_str())
		|| h.get("origin").is_some_and(|v| v != format!("http://{host}").as_str())
		|| !(bootstrap || valid)
	{
		return Err(StatusCode::FORBIDDEN);
	}
	if req.uri().path().starts_with("/api/client/definitions") && req.method() != "GET" {
		return Err(StatusCode::NOT_IMPLEMENTED);
	}
	let mut response = next.run(req).await;
	let headers = response.headers_mut();
	if bootstrap {
		let value = format!("{cookie}; HttpOnly; SameSite=Strict; Path=/");
		headers.insert(
			"set-cookie",
			value.parse().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
		);
	}
	headers.insert("cache-control", "no-store".parse().unwrap());
	headers.insert("referrer-policy", "same-origin".parse().unwrap());
	headers.insert("content-security-policy",
		"default-src 'none'; frame-ancestors 'none'; base-uri 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; media-src blob:".parse().unwrap());
	Ok(response)
}
