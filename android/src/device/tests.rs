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
fn prefer_native_then_settings_then_model() {
	let unused = || -> Option<String> { panic!("unexpected fallback") };
	assert_eq!(label(Some(" Küche 📱 ".into()), unused, unused), "Küche 📱");
	for native in [None, Some(" \t".into())] {
		assert_eq!(label(native, || Some(" Phone ".into()), unused), "Phone");
	}
	for name in [None, Some(" \t".into())] {
		assert_eq!(label(None, || name, || Some(" Pixel 9 ".into())), "Pixel 9");
	}
	assert_eq!(label(None, || None, || None), "Device");
	assert_eq!(label(None, || None, || Some(" ".into())), "Device");
}

#[tokio::test]
async fn client_title_tracks_renames() {
	let setting = Arc::new(Mutex::new((None, None)));
	let source = setting.clone();
	let app = web::mount_named(Router::new(), Bytes::new(), Bytes::new(), move || {
		let (native, global) = source.lock().unwrap().clone();
		Some(label(native, || global, || Some("POCO".into())))
	});
	for (native, global, expected) in [
		(None, Some("Office phone"), "Office phone"),
		(None, Some("  Küche & 📱  "), "Küche & 📱"),
		(None, None, "POCO"),
		(Some("Office phone"), Some("POCO F6"), "Office phone"),
		(Some("  Küche & 📱  "), Some("POCO F6"), "Küche & 📱"),
		(Some(" "), Some("POCO F6"), "POCO F6"),
	] {
		*setting.lock().unwrap() = (native.map(str::to_owned), global.map(str::to_owned));
		let request = Request::get("/api/client").body(Body::empty()).unwrap();
		let response = app.clone().oneshot(request).await.unwrap();
		assert_eq!(response.status(), 200);
		let body = to_bytes(response.into_body(), 1024).await.unwrap();
		let client: serde_json::Value = serde_json::from_slice(&body).unwrap();
		assert_eq!(client["host"], expected);
		assert_eq!(client["profile"], "client");
	}
}
