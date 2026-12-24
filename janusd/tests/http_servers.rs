// SPDX-License-Identifier: GPL-3.0-or-later

//! A host is the root of a tree, even when several hosts share an address.

mod common;
mod http_common;

use http_common::{body_bytes, empty_request, json_request, send};
use serde_json::{Value, json};

#[tokio::test]
async fn forest_roots_are_distinct() {
	let state = http_common::state("servers");
	let repo = json!({"schema_version":1,"name":"photos","server":"a","location":"file:///backup"});
	let put = || json_request("PUT", "/api/repos/photos", &repo);
	assert_eq!(send(state.clone(), put()).await.status(), 422);
	for (name, series, status) in [("a", None, 204), ("b", Some("2"), 204)] {
		let mut data = json!({"schema_version":1,"name":name,"host":"example.org","port":22});
		if let Some(v) = series {
			data["borg_version"] = json!(v);
		}
		let request = json_request("PUT", &format!("/api/servers/{name}"), &data);
		assert_eq!(send(state.clone(), request).await.status(), status);
	}
	assert_eq!(send(state.clone(), put()).await.status(), 204);
	for (path, expected) in [
		("/api/servers/a", "a"),
		("/api/servers/b", "b"),
		("/api/repos/photos", "a"),
	] {
		let response = send(state.clone(), empty_request("GET", path)).await;
		let data: Value = serde_json::from_slice(&body_bytes(response).await).unwrap();
		assert!(data.get("borg_version").is_none());
		assert_eq!(data.get("server").unwrap_or(&data["name"]), expected);
	}
	let page = send(state, empty_request("GET", "/api/servers?after=a&limit=1")).await;
	let data: Value = serde_json::from_slice(&body_bytes(page).await).unwrap();
	assert_eq!(data[0]["name"], "b");
}
