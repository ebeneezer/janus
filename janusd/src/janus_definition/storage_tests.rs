// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::{
	body::{Body, to_bytes},
	http::Request,
};
use janusd::janus_kv::SqliteStore;
use serde_json::json;
use tower::ServiceExt;

async fn call(app: &Router, path: &str, method: &str, body: Value, status: u16) -> Value {
	let req = Request::builder()
		.uri(path)
		.method(method)
		.header("Content-Type", "application/json")
		.body(Body::from(body.to_string()))
		.unwrap();
	let res = app.clone().oneshot(req).await.unwrap();
	assert_eq!(res.status(), status);
	let bytes = to_bytes(res.into_body(), 8192).await.unwrap();
	if status == 204 {
		assert!(bytes.is_empty());
		return Value::Null;
	}
	serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn definitions_and_taskbar_share_lifecycle() {
	let db = Arc::new(SqliteStore::open(std::path::Path::new(":memory:")).unwrap());
	let app = routes(db.clone());
	let list = "/api/client/definitions";
	let id = "f".repeat(32);
	let path = format!("{list}/{id}");
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"backup","repo":"repo","paths":["/srv"]}});
	call(&app, &path, "PUT", task.clone(), 204).await;
	let app = routes(db);
	let headers = call(&app, list, "GET", Value::Null, 200).await;
	assert_eq!(headers[0]["id"], id);
	assert_eq!(headers[0]["count"], 1);
	let mut invalid = task.clone();
	invalid["action"]["paths"] = json!([]);
	call(&app, &path, "PUT", invalid, 400).await;
	let saved = call(&app, &path, "GET", Value::Null, 200).await;
	assert_eq!(saved["action"], task["action"]);
	call(&app, &path, "DELETE", Value::Null, 204).await;
	assert_eq!(call(&app, list, "GET", Value::Null, 200).await, json!([]));
	call(&app, &path, "GET", Value::Null, 404).await;
}
