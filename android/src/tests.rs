// SPDX-License-Identifier: GPL-3.0-or-later
use super::session;
use axum::{Router, body::Body, http::Request, routing::get};
use std::collections::BTreeMap;
use tower::ServiceExt;

type Identity = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[path = "identity.rs"]
mod identity;

#[path = "tls.rs"]
mod tls;

#[tokio::test]
async fn webview_only() -> Result<()> {
	let host = "127.0.0.1:5555";
	let app = Router::new()
		.route("/", get(|| async {}))
		.route("/api/client", get(|| async {}));
	let app = session::protect(app, host.into(), "private".into());
	let call = |path: &str, name: &str, value: &str, origin: &str| {
		let req = Request::get(path)
			.header("host", host)
			.header(name, value)
			.header("origin", origin)
			.body(Body::empty())
			.unwrap();
		app.clone().oneshot(req)
	};
	let origin = "http://127.0.0.1:5555";
	let res = call("/", "x-janus-start", "private", origin).await?;
	assert_eq!(res.status(), 200);
	assert!(
		res.headers()["set-cookie"]
			.to_str()?
			.contains("HttpOnly; SameSite=Strict")
	);
	assert_eq!(
		call("/api/client", "cookie", "janus=private", origin).await?.status(),
		200
	);
	for (key, value, from) in [
		("cookie", "janus=other", origin),
		("cookie", "janus=private", "http://127.0.0.1:6666"),
		("x-janus-start", "private", origin),
		("x-janus-start", "", origin),
	] {
		assert_eq!(call("/api/client", key, value, from).await?.status(), 403);
	}
	Ok(())
}
