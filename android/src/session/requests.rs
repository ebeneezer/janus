// SPDX-License-Identifier: GPL-3.0-or-later
//! No browser-supplied authorities, headers, credentials or arbitrary protocols.
use axum::{
	body::Body,
	http::{Request, StatusCode as Code, Uri},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Call {
	pub(super) id: u32,
	pub(super) path: Option<String>,
	method: Option<String>,
	body: Option<String>,
	#[serde(default)]
	binary: bool,
}

impl Call {
	pub(super) fn request(self) -> Result<Request<Body>, Code> {
		let path = self.path.ok_or(Code::BAD_REQUEST)?;
		let method = self.method.as_deref().unwrap_or("GET");
		if path.len() > 16384 || !path.starts_with("/api/") || path.contains(['#', '\\']) {
			return Err(Code::FORBIDDEN);
		}
		let uri: Uri = path.parse().map_err(|_| Code::BAD_REQUEST)?;
		if !matches!(method, "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
			return Err(Code::METHOD_NOT_ALLOWED);
		}
		if uri.path().starts_with("/api/client/definitions") && method != "GET" {
			return Err(Code::NOT_IMPLEMENTED);
		}
		let mut request = Request::builder().method(method).uri(uri);
		let body = if self.binary {
			if path != "/api/android/invitation" || method != "POST" {
				return Err(Code::FORBIDDEN);
			}
			STANDARD
				.decode(self.body.ok_or(Code::BAD_REQUEST)?)
				.map_err(|_| Code::BAD_REQUEST)?
		} else {
			request = request.header("content-type", "application/json");
			self.body.unwrap_or_default().into_bytes()
		};
		if body.len() > 2 * 1024 * 1024 {
			return Err(Code::PAYLOAD_TOO_LARGE);
		}
		request.body(Body::from(body)).map_err(|_| Code::BAD_REQUEST)
	}
}
