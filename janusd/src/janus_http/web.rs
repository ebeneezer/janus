// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional, read-only API landing page served alongside the REST API.

use std::{fs, io, path::Path};

use axum::Router;
use axum::body::Bytes;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::routing::get;

/// Load the two known web assets at startup. No request path reaches the filesystem.
pub fn with_web_root(app: Router, root: &Path) -> io::Result<Router> {
	if !root.is_absolute() {
		return Err(io::Error::new(
			io::ErrorKind::InvalidInput,
			"JANUSD_WEB_ROOT must be absolute",
		));
	}
	let page = Bytes::from(fs::read(root.join("index.html"))?);
	let icon = Bytes::from(fs::read(root.join("assets/janus-app-icon-256.png"))?);
	let index = get(move || async move {
		(
			[(CONTENT_TYPE, "text/html; charset=utf-8"), (CACHE_CONTROL, "no-store")],
			page,
		)
	});
	Ok(app.route("/", index.clone()).route("/index.html", index).route(
		"/assets/janus-app-icon-256.png",
		get(move || async move { ([(CONTENT_TYPE, "image/png")], icon) }),
	))
}
