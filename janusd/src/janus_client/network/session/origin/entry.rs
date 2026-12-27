// SPDX-License-Identifier: GPL-3.0-or-later
//! Cross-site entry is restricted to public navigation and the HTTPS icon probe.
use super::{HeaderMap, Method};

pub(in super::super) fn page(h: &HeaderMap, method: &Method, path: &str) -> bool {
	matches!(*method, Method::GET | Method::HEAD)
		&& matches!(path, "/" | "/index.html")
		&& !h.contains_key("origin")
		&& h.get("sec-fetch-mode").is_none_or(|v| v == "navigate")
		&& h.get("sec-fetch-dest").is_none_or(|v| v == "document")
		&& (!h.contains_key("sec-fetch-site") || h.contains_key("sec-fetch-mode") && h.contains_key("sec-fetch-dest"))
}

/// A private offline installer may check HTTPS trust using only the public icon.
pub(in super::super) fn icon(req: &axum::extract::Request) -> bool {
	req.method() == Method::GET
		&& req.uri().path() == "/assets/janus-app-icon-256.png"
		&& req.headers().get("sec-fetch-dest").is_some_and(|v| v == "image")
		&& !req.headers().contains_key("origin")
}
