// SPDX-License-Identifier: GPL-3.0-or-later
//! An actual QR frame must preview the issuer without attempting enrollment.
use crate::{photo, session};
use axum::{Router, body::Body, http::Request};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use qrcode::{Color, QrCode};
use serde_json::Value;
use tower::ServiceExt;

#[tokio::test]
async fn preview_issuer() {
	let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
	let addr = "192.0.2.1:8421";
	let ticket = crate::janus_hive::invite::Ticket {
		server: "Studio".into(),
		addr: addr.parse().unwrap(),
		ca: cert.cert.pem(),
		code: B64.encode([11; 32]),
	};
	let key = B64.encode(serde_json::to_vec(&ticket).unwrap());
	let qr = QrCode::new(&key).unwrap();
	let size = (qr.width() + 8) * 6;
	let mut frame = (size as u16).to_be_bytes().repeat(2);
	for y in 0..size {
		for x in 0..size {
			let (u, v) = ((x / 6).wrapping_sub(4), (y / 6).wrapping_sub(4));
			let black = u.max(v) < qr.width() && qr[(u, v)] == Color::Dark;
			frame.push(if black { 0 } else { 255 });
		}
	}
	let host = "127.0.0.1:5718";
	let app = session::protect(photo::attach(Router::new()), host.into(), "local".into());
	let r = Request::post("/api/ios/invitation")
		.header("host", host)
		.header("origin", format!("http://{host}"))
		.header("cookie", "janus=local")
		.body(Body::from(frame))
		.unwrap();
	let response = app.oneshot(r).await.unwrap();
	assert_eq!(response.status(), 200);
	assert_eq!(response.headers()["cache-control"], "no-store");
	let data = axum::body::to_bytes(response.into_body(), 16384).await.unwrap();
	let body: Value = serde_json::from_slice(&data).unwrap();
	assert_eq!(body["server"], "Studio");
	assert_eq!(body["address"], addr);
	assert!(body["key"] == key);
}
