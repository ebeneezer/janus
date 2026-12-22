// SPDX-License-Identifier: GPL-3.0-or-later

//! The API landing page serves only its two assets and leaves other routes intact.

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::routing::get;
use http_body_util::BodyExt;
use janusd::janus_http::web::with_web_root;
use tower::ServiceExt;

#[tokio::test]
async fn web_routes() {
	let path = std::env::temp_dir().join(format!("janusd-web-{}", std::process::id()));
	std::fs::create_dir(&path).unwrap();
	std::fs::create_dir(path.join("assets")).unwrap();
	assert!(with_web_root(Router::new(), &path).is_err());
	std::fs::write(path.join("index.html"), "test page").unwrap();
	std::fs::write(path.join("assets/janus-app-icon-256.png"), "icon").unwrap();
	std::fs::write(path.join("private"), "secret").unwrap();
	let api = Router::new().route("/api/health", get(|| async { "ok" }));
	let app = with_web_root(api, &path).unwrap();
	std::fs::remove_dir_all(path).unwrap();
	for (uri, code, body) in [
		("/", 200, "test page"),
		("/index.html", 200, "test page"),
		("/assets/janus-app-icon-256.png", 200, "icon"),
		("/api/health", 200, "ok"),
		("/private", 404, ""),
		("/assets/../private", 404, ""),
	] {
		let request = Request::get(uri).body(Body::empty()).unwrap();
		let response = app.clone().oneshot(request).await.unwrap();
		assert_eq!(response.status(), code);
		assert_eq!(response.into_body().collect().await.unwrap().to_bytes(), body);
	}
}
