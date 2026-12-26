// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{Extension, body::Body, http::Request, routing::get};
use tower::ServiceExt;

#[tokio::test]
#[ignore = "JANUS_TEST_WEB_DNS must resolve to JANUS_TEST_WEB_IP on the tailnet"]
async fn verified_name_opens_only_the_bound_ip() {
	let host = std::env::var("JANUS_TEST_WEB_DNS").unwrap();
	let ip = std::env::var("JANUS_TEST_WEB_IP").unwrap();
	let name = format!("{host}:8420");
	let auth = Sessions::new(&file::Client::default()).unwrap();
	let app = guard::attach(Router::new().route("/", get(async || "ok")), auth);
	let send = |address: &str, method: &str, path: &str| {
		let link = Link {
			local: address.parse().unwrap(),
			peer: "100.102.144.91".parse().unwrap(),
			tailnet: true,
		};
		let req = Request::builder()
			.method(method)
			.uri(path)
			.header("host", &name)
			.body(Body::empty())
			.unwrap();
		app.clone().layer(Extension(link)).oneshot(req)
	};
	let addr = format!("{ip}:8420");
	let response = send(&addr, "GET", "/").await.unwrap();
	assert_eq!(response.status(), 303);
	assert_eq!(response.headers()["location"], format!("http://{addr}/"));
	assert_eq!(response.headers()["cache-control"], "no-store");
	assert!(response.headers().get("set-cookie").is_none());
	for (method, path) in [("POST", PATH), ("GET", "/api/client/peers")] {
		assert_eq!(send(&addr, method, path).await.unwrap().status(), 403);
	}
	assert_eq!(send("100.120.112.99:8420", "GET", "/").await.unwrap().status(), 403);
}
