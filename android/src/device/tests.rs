// SPDX-License-Identifier: GPL-3.0-or-later
use super::label;
use axum::{
	Router,
	body::{Body, Bytes, to_bytes},
	http::Request,
};
use janusd::janus_http::web;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

#[test]
fn prefer_settings_then_model() {
	assert_eq!(label(Some(" Phone ".into()), || panic!()), "Phone");
	for name in [None, Some(" \t".into())] {
		assert_eq!(label(name, || Some(" Pixel 9 ".into())), "Pixel 9");
	}
	assert_eq!(label(None, || None), "Device");
	assert_eq!(label(None, || Some(" ".into())), "Device");
}

#[tokio::test]
async fn client_title_tracks_renames() {
	let setting = Arc::new(Mutex::new(None));
	let source = setting.clone();
	let app = web::mount_named(Router::new(), Bytes::new(), Bytes::new(), move || {
		Some(label(source.lock().unwrap().clone(), || Some("POCO".into())))
	});
	for (value, expected) in [
		(Some("Office phone"), "Office phone"),
		(Some("  Küche & 📱  "), "Küche & 📱"),
		(None, "POCO"),
	] {
		*setting.lock().unwrap() = value.map(str::to_owned);
		let request = Request::get("/api/client").body(Body::empty()).unwrap();
		let response = app.clone().oneshot(request).await.unwrap();
		assert_eq!(response.status(), 200);
		let body = to_bytes(response.into_body(), 1024).await.unwrap();
		let client: serde_json::Value = serde_json::from_slice(&body).unwrap();
		assert_eq!(client["host"], expected);
		assert_eq!(client["profile"], "client");
	}
}
