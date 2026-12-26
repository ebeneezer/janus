// SPDX-License-Identifier: GPL-3.0-or-later

//! Local client UI and profile.

use std::{fs, io, path::Path};

use axum::Router;
use axum::body::Bytes;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::routing::get;

/// Load only the two known assets at startup.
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
/// Serve the UI with the local host name.
pub fn mount(app: Router, page: Bytes, icon: Bytes) -> Router {
	mount_named(app, page, icon, || {
		fs::read_to_string("/etc/hostname").ok().map(|n| n.trim().to_owned())
	})
}

/// Resolve the display name per request.
pub fn mount_named(
	app: Router,
	page: Bytes,
	icon: Bytes,
	host: impl Fn() -> Option<String> + Clone + Send + Sync + 'static,
) -> Router {
	let index = get(move || async move {
		(
			[(CONTENT_TYPE, "text/html; charset=utf-8"), (CACHE_CONTROL, "no-store")],
			page,
		)
	});
	let about = get(move || async move {
		axum::Json(serde_json::json!({
			"profile": "client",
			"android": cfg!(target_os = "android"),
			"version": env!("CARGO_PKG_VERSION"),
			"host": host()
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

/// Return JSON null for a fresh workspace.
pub fn with_workspace(app: Router, cfg: crate::janus_cfg::CfgStore) -> Router {
	app.route(
		"/api/client/workspace",
		get(move || async move {
			let value = cfg.get("janus-workspace").await.map_err(super::ApiError::from)?;
			Ok::<_, super::ApiError>(axum::Json(value))
		}),
	)
}
