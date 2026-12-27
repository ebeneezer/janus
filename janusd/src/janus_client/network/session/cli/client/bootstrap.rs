// SPDX-License-Identifier: GPL-3.0-or-later
use super::BoxError;
use aws_lc_rs::digest::{SHA256, digest};
use base64::{Engine, engine::general_purpose::STANDARD};
const STYLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/bootstrap.css"));
const OPEN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/bootstrap.ts"));
mod certificate;
pub(super) fn page(data: &str, link: Option<&str>) -> Result<(), BoxError> {
	let mut csp = String::from("default-src 'none'; base-uri 'none'; style-src 'unsafe-inline'");
	let mut action = String::new();
	let title = if let Some(href) = link {
		let (base, token) = href.split_once("/#first=").ok_or("invalid installer link")?;
		let url = base.parse::<hyper::Uri>()?;
		if url.scheme_str() != Some("https")
			|| url.authority().is_none()
			|| !base
				.bytes()
				.all(|b| b.is_ascii_alphanumeric() || b":/.-[]".contains(&b))
			|| token.len() != 32
			|| !token.bytes().all(|b| b.is_ascii_hexdigit())
		{
			return Err("invalid installer link".into());
		}
		let hash = STANDARD.encode(digest(&SHA256, OPEN.as_bytes()));
		csp += &format!("; img-src {base}; script-src 'sha256-{hash}'");
		action = format!(
			r#"<p>Janus will open automatically when trusted. This private page grants full access once for ten minutes. Do not share it.</p><a id="open" href="{href}">Open Janus</a><script>{OPEN}</script>"#
		);
		"First browser"
	} else {
		"Trust this Hive"
	};
	let body = certificate::render(data, link.is_some())?;
	println!(
		r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="{csp}"><meta name="referrer" content="no-referrer">
<title>Janus · {title}</title><style>{STYLE}</style>
<main><strong>JANUS</strong><h1>{title}</h1>{body}{action}</main></html>"#
	);
	Ok(())
}
