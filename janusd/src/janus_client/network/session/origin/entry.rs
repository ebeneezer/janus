// SPDX-License-Identifier: GPL-3.0-or-later
//! Only navigation to the public document can arrive from a different site.
use super::{HeaderMap, Method};

pub(in super::super) fn page(h: &HeaderMap, method: &Method, path: &str) -> bool {
	matches!(*method, Method::GET | Method::HEAD)
		&& matches!(path, "/" | "/index.html")
		&& !h.contains_key("origin")
		&& h.get("sec-fetch-mode").is_none_or(|v| v == "navigate")
		&& h.get("sec-fetch-dest").is_none_or(|v| v == "document")
		&& (!h.contains_key("sec-fetch-site") || h.contains_key("sec-fetch-mode") && h.contains_key("sec-fetch-dest"))
}
