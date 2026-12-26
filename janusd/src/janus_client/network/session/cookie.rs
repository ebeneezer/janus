// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Sessions, hmac};
use axum::http::HeaderMap;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LIFE: u64 = 30 * 86400;

pub(super) fn now() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs()
}

impl Sessions {
	pub(super) fn cookie(&self, scope: &str, port: u16, start: u64) -> String {
		let expires = start + LIFE;
		let mac = hmac::sign(&self.key.read().unwrap(), format!("{expires}|{scope}").as_bytes());
		let tag = B64.encode(mac.as_ref());
		format!("__Secure-janus-{port}={expires}.{tag}; Secure; HttpOnly; SameSite=Strict; Path=/api/; Max-Age={LIFE}")
	}
	pub(super) fn check(&self, h: &HeaderMap, scope: &str, port: u16, time: u64) -> Option<Duration> {
		let prefix = format!("__Secure-janus-{port}=");
		let mut tokens = h
			.get_all("cookie")
			.iter()
			.filter_map(|v| v.to_str().ok())
			.flat_map(|s| s.split(';'))
			.filter_map(|p| p.trim().strip_prefix(&prefix));
		let (exp, tag) = tokens.next()?.split_once('.')?;
		let remaining = exp.parse::<u64>().ok()?.checked_sub(time)?;
		if tokens.next().is_some() || remaining == 0 || remaining > LIFE {
			return None;
		}
		hmac::verify(
			&self.key.read().unwrap(),
			format!("{exp}|{scope}").as_bytes(),
			&B64.decode(tag).ok()?,
		)
		.ok()?;
		Some(Duration::from_secs(remaining))
	}
}
