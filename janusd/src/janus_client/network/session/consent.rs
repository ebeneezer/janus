// SPDX-License-Identifier: GPL-3.0-or-later
//! Local approval covers one browser's first QR enrollment only.
use super::{Arc, Instant, Mutex, Sessions, hmac};
use axum::http::StatusCode as Code;
use std::time::Duration;
pub(super) const PATH: &str = "/api/client/join/ready";
pub(super) const QR: &str = "/api/client/join/qr";
pub(super) type Slot = Arc<Mutex<Option<(Instant, String)>>>;
mod ready;
pub(super) use ready::status;

impl Sessions {
	pub(super) fn approve(&self, code: &str) -> Result<&'static str, super::BoxError> {
		if code.len() != 16 || !code.bytes().all(|v| v.is_ascii_hexdigit()) {
			return Err("invalid browser challenge".into());
		}
		*self.consent.lock().map_err(|_| "busy")? = Some((Instant::now(), code.to_ascii_lowercase()));
		Ok("QR enrollment enabled for this browser for two minutes.")
	}

	fn challenge(&self, scope: &str, nonce: &str) -> Result<String, Code> {
		if nonce.len() != 32 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
			return Err(Code::BAD_REQUEST);
		}
		let key = self.key.read().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		let tag = hmac::sign(&key, format!("join|{scope}|{nonce}").as_bytes());
		Ok(tag.as_ref()[..8].iter().map(|b| format!("{b:02x}")).collect())
	}
	fn matches(&self, code: &str) -> bool {
		self.consent.lock().is_ok_and(|slot| {
			slot
				.as_ref()
				.is_some_and(|(start, c)| start.elapsed() < Duration::from_secs(120) && c == code)
		})
	}
	pub(super) fn permitted(&self, scope: &str, req: &axum::extract::Request) -> bool {
		req.uri().path() == QR
			&& req.method() == axum::http::Method::POST
			&& req
				.headers()
				.get("janus-join")
				.and_then(|v| v.to_str().ok())
				.and_then(|nonce| self.challenge(scope, nonce).ok())
				.is_some_and(|c| self.matches(&c))
	}
}
