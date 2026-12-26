// SPDX-License-Identifier: GPL-3.0-or-later
use super::{photo, session};
use axum::{Router, body::Body, http::Request};
use tower::ServiceExt;

#[tokio::test]
async fn camera_boundary() {
	let host = "127.0.0.1:5718";
	let api = session::protect(photo::attach(Router::new()), host.into(), "test".into());
	let call = |body: Vec<u8>, cookie| {
		let req = Request::post("/api/ios/invitation")
			.header("host", host)
			.header("cookie", cookie)
			.body(Body::from(body))
			.unwrap();
		api.clone().oneshot(req)
	};
	let token = "janus=test";
	assert_eq!(call(vec![], "invalid").await.unwrap().status(), 403);
	for bytes in [vec![], vec![0, 40, 0, 40], vec![255; 100]] {
		assert_eq!(call(bytes, token).await.unwrap().status(), 400);
	}
	assert_eq!(call(vec![0; 2400 * 2400 + 5], token).await.unwrap().status(), 413);
	let mut blank = vec![0, 80, 0, 80];
	blank.resize(6404, 255);
	let r = call(blank, token).await.unwrap();
	assert_eq!(r.status(), 200);
	let data = axum::body::to_bytes(r.into_body(), 4096).await.unwrap();
	let json: serde_json::Value = serde_json::from_slice(&data).unwrap();
	assert!(json["error"].is_string());
	assert!(json.get("key").is_none());
}
