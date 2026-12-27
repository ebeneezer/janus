// SPDX-License-Identifier: GPL-3.0-or-later
use super::BoxError;
const STYLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/bootstrap.css"));

pub(super) fn page(href: &str) -> Result<(), BoxError> {
	let (base, token) = href.split_once("/#first=").ok_or("invalid installer link")?;
	let url = base.parse::<hyper::Uri>()?;
	if url.scheme_str() != Some("http")
		|| url.authority().is_none()
		|| !base
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || b":/.-[]".contains(&b))
		|| token.len() != 32
		|| !token.bytes().all(|b| b.is_ascii_hexdigit())
	{
		return Err("invalid installer link".into());
	}
	println!(
		r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; style-src 'unsafe-inline'">
<meta name="referrer" content="no-referrer"><meta http-equiv="refresh" content="0;url={href}">
<title>Janus · First browser</title><style>{STYLE}</style>
<main><strong>JANUS</strong><h1>First browser</h1>
<p>This private link grants full access once within ten minutes. Use HTTP only on a trusted network.</p>
<a href="{href}">Open Janus</a></main></html>"#
	);
	Ok(())
}
