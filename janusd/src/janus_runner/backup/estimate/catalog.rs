// SPDX-License-Identifier: GPL-3.0-or-later
//! Match only permitted client paths.
use super::{Code, Json, roots};
use crate::janus_hive::Hub;
use axum::extract::{Query, State};
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};

#[derive(serde::Deserialize)]
pub(crate) struct Target {
	server: String,
	repo: String,
}

pub(crate) async fn catalog(
	State(h): State<Hub>,
	Query(t): Query<Target>,
	Json(paths): Json<Vec<String>>,
) -> Result<Json<Value>, Code> {
	let paths = roots(paths)?;
	let p = h.peer(&t.server).ok_or(Code::NOT_FOUND)?;
	let req = hyper::Request::post("/api/catalog/backup-size");
	let keys: Vec<_> = paths.iter().map(|s| &s[1..]).collect();
	let body = serde_json::to_vec(&(t.repo, keys)).map_err(|_| Code::BAD_REQUEST)?;
	let data = tokio::time::timeout(Duration::from_secs(5), p.send(req, body))
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map_err(|_| Code::BAD_GATEWAY)?;
	let sizes: BTreeMap<String, u64> = serde_json::from_value(data).map_err(|_| Code::BAD_GATEWAY)?;
	preview(paths, &sizes)
}

fn preview(paths: Vec<String>, sizes: &BTreeMap<String, u64>) -> Result<Json<Value>, Code> {
	let mut bytes = None;
	let mut missing = Vec::new();
	for path in paths {
		match sizes.get(&path[1..]) {
			Some(n) => bytes = Some(bytes.unwrap_or(0u64).checked_add(*n).ok_or(Code::BAD_GATEWAY)?),
			None => missing.push(path),
		}
	}
	Ok(Json(json!({"bytes":bytes.map(|n|n.to_string()),"missing":missing})))
}

#[test]
fn only_unindexed_roots_need_a_walk() {
	let paths = ["/dir", "/file", "/new"].map(String::from);
	let counts = BTreeMap::from([("dir".into(), 85), ("file".into(), 0)]);
	let Json(result) = preview(paths.into(), &counts).unwrap();
	assert_eq!(result, json!({"bytes":"85","missing":["/new"]}));
}
