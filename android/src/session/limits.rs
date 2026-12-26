// SPDX-License-Identifier: GPL-3.0-or-later
use super::requests::Call;
use axum::http::StatusCode;
use serde_json::{from_value, json};

#[test]
fn restrict_scope() {
	for (path, method, code) in [
		("https://example.org/api/client", "GET", 403),
		("//example.org/api/client", "GET", 403),
		("/", "GET", 403),
		("/api/client#abc", "GET", 403),
		("/api/client", "CONNECT", 405),
		("/api/client/definitions/name?server=X", "PUT", 501),
		("/api/client/definitions/name", "PATCH", 501),
		("/api/client/definitions/name", "DELETE", 501),
	] {
		let call: Call = from_value(json!({"id":1,"path":path,"method":method})).unwrap();
		assert_eq!(call.request().unwrap_err().as_u16(), code)
	}
	let raw = json!({"id":1,"path":"/api/client","headers":{"host":"other"}});
	assert!(from_value::<Call>(raw).is_err());
	let raw = json!({"id":1,"path":"/api/client","binary":true});
	assert_eq!(
		from_value::<Call>(raw).unwrap().request().unwrap_err(),
		StatusCode::FORBIDDEN
	);
	let raw = json!({"id":1,"path":"/api/android/invitation","method":"POST","binary":true,"body":"??"});
	assert_eq!(
		from_value::<Call>(raw).unwrap().request().unwrap_err(),
		StatusCode::BAD_REQUEST
	);
	let raw = json!({"id":1,"path":"/api/client","method":"PUT","body":"x".repeat(2097153)});
	assert_eq!(
		from_value::<Call>(raw).unwrap().request().unwrap_err(),
		StatusCode::PAYLOAD_TOO_LARGE
	);
}
