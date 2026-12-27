// SPDX-License-Identifier: GPL-3.0-or-later
//! Exercise the mobile request after photo decoding against two real, isolated servers.
use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;
mod lab;

async fn post(app: &Router, kind: &str, key: &str) -> Code {
	let req = Request::post(format!("/api/client/{kind}"))
		.header("Content-Type", "application/json")
		.body(Body::from(serde_json::to_vec(key).unwrap()))
		.unwrap();
	let response = app.clone().oneshot(req).await.unwrap();
	let status = response.status();
	if status == Code::OK {
		let data = axum::body::to_bytes(response.into_body(), 1024).await.unwrap();
		assert_eq!(data.as_ref(), b"\"beta\"");
	}
	status
}

#[tokio::test]
#[ignore = "set JANUS_TEST_BINARY to a Linux Janus server supporting QR pairing"]
async fn mobile_server_pair() {
	if lab::isolate() {
		return;
	}
	use crate::janus_client::file;
	let (a, first) = lab::create("alpha");
	let (b, next) = lab::create("beta");
	let h = Hub::default();
	let app = attach(Router::new()).with_state(h.clone());
	assert_eq!(post(&app, "servers", &next).await, 409);
	assert_eq!(post(&app, "join", &first).await, 204);
	let id = file::load().unwrap().identity;
	assert_eq!(post(&app, "servers", &first).await, 409);
	assert_eq!(post(&app, "servers", &next).await, 200);
	let mut seen = h.revision.subscribe();
	timeout(Duration::from_secs(20), async {
		while h.names().len() != 2 {
			seen.changed().await.unwrap();
		}
	})
	.await
	.unwrap();
	let updated = file::load().unwrap();
	assert_eq!(h.names(), ["alpha", "beta"]);
	assert_eq!(h.primary(), "alpha");
	assert!(updated.identity["key.pem"] == id["key.pem"]);
	assert!(updated.identity["cert.pem"] == id["cert.pem"]);
	assert_eq!(post(&app, "servers", &next).await, 409);
	drop((a, b));
}
