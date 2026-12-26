// SPDX-License-Identifier: GPL-3.0-or-later

//! Janus client UI served alongside the REST API.

use std::{fs, io, path::Path};

use axum::Router;
use axum::body::Bytes;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::routing::get;

/// Load both UI assets once.
pub fn with_web_root(app: Router, root: &Path) -> io::Result<Router> {
	if !root.is_absolute() {
		return Err(io::Error::new(
			io::ErrorKind::InvalidInput,
			"JANUSD_WEB_ROOT must be absolute",
		));
	}
	let page = Bytes::from(fs::read(root.join("index.html"))?);
	let icon = Bytes::from(fs::read(root.join("assets/janus-app-icon-256.png"))?);
	Ok(mount(app, page, icon))
}
/// Mount the embedded UI.
pub fn mount(app: Router, page: Bytes, icon: Bytes) -> Router {
	let index = get(move || async move {
		(
			[(CONTENT_TYPE, "text/html; charset=utf-8"), (CACHE_CONTROL, "no-store")],
			page,
		)
	});
	let about = get(|| async {
		let os = std::env::consts::OS;
		let host = match os {
			"ios" => Some("iOS".into()),
			"android" => Some("Android".into()),
			_ => fs::read_to_string("/etc/hostname").ok().map(|n| n.trim().to_owned()),
		};
		axum::Json(serde_json::json!({
			"profile": "client",
			"android": os == "android",
			"mobile": matches!(os, "android" | "ios").then_some(os),
			"version": env!("CARGO_PKG_VERSION"),
			"host": host
		}))
	});
	app.route("/api/client", about)
		.route("/", index.clone())
		.route("/index.html", index)
		.route(
			"/assets/janus-app-icon-256.png",
			get(move || async move { ([(CONTENT_TYPE, "image/png")], icon) }),
		)
}

/// Return the stored workspace or null.
pub fn with_workspace(app: Router, cfg: crate::janus_cfg::CfgStore) -> Router {
	app.route(
		"/api/client/workspace",
		get(move || async move {
			let value = cfg.get("janus-workspace").await.map_err(super::ApiError::from)?;
			Ok::<_, super::ApiError>(axum::Json(value))
		}),
	)
}
