// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{io::Cursor, os::unix::fs::symlink};

#[test]
fn only_extract_binary() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let base = tmp.path();
	for name in [
		"index.html",
		"package.json",
		"package-lock.json",
		"tsconfig.json",
		"vite.config.ts",
		"binary",
	] {
		fs::write(base.join(name), name)?;
	}
	fs::create_dir(base.join("src"))?;
	fs::write(base.join("src/App.svelte"), b"test")?;
	symlink("../binary", base.join("src/link"))?;
	let zip = sources::archive(base, &base.join("binary"))?;
	let mut check = zip::ZipArchive::new(Cursor::new(&zip))?;
	assert_eq!(check.len(), 7);
	assert!(check.by_name("sources/src/App.svelte").is_ok());
	assert!(check.by_name("sources/src/link").is_err());
	let mut data = vec![0; 64 + crate::janus_release::platform::TARGET.len() + 8];
	data.extend(zip);
	let dir = tempfile::tempdir()?;
	let path = dir.path().join("program");
	install::extract(&data, &path)?;
	assert_eq!(fs::read(&path)?, b"binary");
	assert_eq!(fs::read_dir(dir.path())?.count(), 1);
	assert!(install::extract(&data, &path).is_err());
	Ok(())
}

#[tokio::test]
async fn disabled_relay_does_not_request_uploads() -> Result<()> {
	use axum::{Router, body::Body, http::Request};
	use tower::ServiceExt;
	let app = crate::janus_release::attach(Router::new(), None)?;
	let reply = app.oneshot(Request::head("/api/release").body(Body::empty())?).await?;
	assert_eq!(reply.status(), 501);
	Ok(())
}
