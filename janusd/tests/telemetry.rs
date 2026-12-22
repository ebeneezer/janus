// SPDX-License-Identifier: GPL-3.0-or-later

//! Totals, idle stages and observer isolation in both profiles.

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::routing::get;
use http_body_util::BodyExt;
use janusd::janus_telemetry::{Stage, Telemetry};
use serde_json::Value;
use std::time::Duration;
use tower::ServiceExt;

#[tokio::test]
async fn aggregates_without_self_observation() {
	for client in [false, true] {
		let stats = Telemetry::new(client);
		let app = stats
			.clone()
			.attach(Router::new().route("/test", get(|| async { "ok" })));
		for path in ["/test", "/missing"] {
			let req = Request::get(path).body(Body::empty()).unwrap();
			app.clone().oneshot(req).await.unwrap();
		}
		stats.record(Stage::RestoreWrite, Duration::from_millis(2), 8, 4096, false);
		stats.record(Stage::RestoreWrite, Duration::from_millis(1), 1, 17, true);
		for _ in 0..2 {
			let req = Request::get("/api/telemetry").body(Body::empty()).unwrap();
			let res = app.clone().oneshot(req).await.unwrap();
			let data = res.into_body().collect().await.unwrap().to_bytes();
			let value: Value = serde_json::from_slice(&data).unwrap();
			assert_eq!(value["profile"], if client { "client" } else { "server" });
			let stages = &value["stages"];
			assert_eq!(stages["http"]["calls"], "2");
			assert_eq!(stages["http"]["errors"], "1");
			assert!(stages["borg_read"].is_null());
			let write = &stages["restore_write"];
			assert_eq!(write["bytes"], "4113");
			assert_eq!(write["items"], "9");
			assert_eq!(write["total_us"], "3000");
			assert_eq!(write["max_us"], "2000");
		}
	}
}
