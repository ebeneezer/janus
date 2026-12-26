// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::platform::ABI,
	Result,
	https::{get, redirect},
	version::{LIMIT, number},
};
use axum::body::Bytes;
use http_body_util::{BodyExt, Limited};
const HOST: &str = "github.com";
const BASE: &str = "/ebeneezer/janus/releases";
const CDN: &str = "release-assets.githubusercontent.com";

pub(super) fn newer(tag: &str, active: u64, skip: u64) -> Result<Option<u64>> {
	let n = number(tag)?;
	Ok((n > active && n != skip).then_some(n))
}

pub(super) async fn fetch(active: u64, skip: u64, key: &super::Public) -> Result<Option<(u64, Bytes)>> {
	let head = get(HOST, &format!("{BASE}/latest"), true).await?;
	let location = redirect(&head)?;
	if location == format!("https://{HOST}{BASE}") {
		return Ok(None);
	}
	let tag = location
		.strip_prefix(&format!("https://{HOST}{BASE}/tag/v"))
		.ok_or("unexpected tag")?;
	let Some(n) = newer(tag, active, skip)? else {
		return Ok(None);
	};
	let path = format!("{BASE}/download/v{tag}/janusd-linux-x86_64-{ABI}.janus");
	let mut r = get(HOST, &path, false).await?;
	if r.status().is_redirection() {
		let url = asset(redirect(&r)?).ok_or("unexpected GitHub asset URL")?;
		r = get(CDN, url, false).await?;
	}
	if r.status() != 200 {
		return Err("release unavailable".into());
	}
	let bytes = Limited::new(r.into_body(), LIMIT).collect().await?.to_bytes();
	if key.verify(&bytes) != Some(n) {
		return Err("release signature, target or tag mismatch".into());
	}
	Ok(Some((n, bytes)))
}
fn asset(url: &str) -> Option<&str> {
	url.strip_prefix(&format!("https://{CDN}")).filter(|path| {
		path
			.strip_prefix("/github-production-release-asset")
			.is_some_and(|tail| tail.starts_with('/') || tail.starts_with('-'))
	})
}
#[test]
fn asset_paths() {
	for (host, ok) in [("", true), (".invalid", false)] {
		for suffix in ["/1/a", "-abc/1/b"] {
			assert_eq!(
				asset(&format!("https://{CDN}{host}/github-production-release-asset{suffix}")).is_some(),
				ok
			);
		}
	}
}
