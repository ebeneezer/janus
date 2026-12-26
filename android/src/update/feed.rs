// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, ota};
use axum::body::Bytes;
use http_body_util::{BodyExt, Limited};
#[path = "../../../packaging/update/https.rs"]
mod https;

const HOST: &str = "github.com";
const BASE: &str = "/ebeneezer/janus/releases";
const ASSET: &str = "janusd-android-arm64-v8a-preview.janus";
const CDN: &str = "release-assets.githubusercontent.com";

pub(super) async fn latest() -> Result<String> {
	let head = https::get(HOST, &format!("{BASE}/latest"), true).await?;
	let location = https::redirect(&head)?;
	let tag = location
		.strip_prefix(&format!("https://{HOST}{BASE}/tag/v"))
		.filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
		.ok_or("unexpected release")?;
	Ok(tag.to_owned())
}

pub(super) async fn download(tag: &str) -> Result<Option<Bytes>> {
	let mut r = https::get(HOST, &format!("{BASE}/download/v{tag}/{ASSET}"), false).await?;
	if r.status() == 404 {
		return Ok(None);
	}
	if r.status().is_redirection() {
		let url = https::redirect(&r)?
			.strip_prefix(&format!("https://{CDN}"))
			.filter(|s| s.starts_with("/github-production-release-asset"))
			.ok_or("unexpected asset")?;
		r = https::get(CDN, url, false).await?;
	}
	if r.status() != 200 {
		return Err("update unavailable".into());
	}
	Ok(Some(
		Limited::new(r.into_body(), ota::LIMIT).collect().await?.to_bytes(),
	))
}
