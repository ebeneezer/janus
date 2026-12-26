// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{Extension, body::Body, http::Request, routing::get};
use tower::ServiceExt;

#[tokio::test]
async fn outside_links_only_open_the_document() {
	let local = "100.88.88.1:8420";
	let link = Link {
		local: local.parse().unwrap(),
		peer: "100.88.88.2".parse().unwrap(),
		reach: crate::janus_client::network::Reach::Tail,
	};
	let auth = Sessions::new(&file::Client::default()).unwrap();
	let base = Router::new().route("/", get(async || "UI"));
	let app = guard::attach(base, auth).layer(Extension(link));
	let navigate = |method: &str, path: &str, dest: &str, host: &str| {
		let req = Request::builder()
			.method(method)
			.uri(path)
			.header("host", host)
			.header("sec-fetch-site", "cross-site")
			.header("sec-fetch-mode", "navigate")
			.header("sec-fetch-dest", dest)
			.header("sec-fetch-user", "?1")
			.body(Body::empty())
			.unwrap();
		app.clone().oneshot(req)
	};
	for (method, path, dest, host, want) in [
		("GET", "/", "document", local, 200),
		("GET", "/", "iframe", local, 403),
		("GET", "/api/client/peers", "document", local, 403),
		("POST", PATH, "document", local, 403),
		("GET", "/", "document", "100.88.88.1:8443", 403),
		("GET", "/", "document", "invalid.example:8080", 403),
	] {
		assert_eq!(navigate(method, path, dest, host).await.unwrap().status(), want);
	}
}
