// SPDX-License-Identifier: GPL-3.0-or-later
use axum::{
	Json,
	body::HttpBody,
	response::{IntoResponse, Response},
};
use janusd::janus_telemetry::{Flow, Telemetry};
use serde_json::Value;

/// Record actual response bytes, independently at the server and client.
pub(super) fn response(data: Value, stats: Telemetry) -> Response {
	let count = data.get("items").and_then(Value::as_array).map(|entries| {
		entries
			.iter()
			.filter(|row| row.get("leaf") == Some(&Value::Bool(true)))
			.count() as u64
	});
	let response = Json(data).into_response();
	if let Some(files) = count {
		stats.transfer(Flow::Catalog, files, response.body().size_hint().exact().unwrap_or(0));
	}
	response
}
