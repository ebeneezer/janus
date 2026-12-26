// SPDX-License-Identifier: GPL-3.0-or-later
//! Package the icon and allow only the signed inline module in this document.
use base64::{Engine, engine::general_purpose::STANDARD};

pub(super) fn render(html: &str, icon: &[u8]) -> Option<(String, String)> {
	let mut bytes = [0; 24];
	aws_lc_rs::rand::fill(&mut bytes).ok()?;
	let nonce = STANDARD.encode(bytes);
	let policy = format!(
		r#"<head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; form-action 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline'; img-src data:; media-src blob:">"#
	);
	let module = format!(r#"<script nonce="{nonce}" type="module""#);
	let tag = r#"<script type="module""#;
	if !html.contains("<head>") || !html.contains(tag) || icon.is_empty() {
		return None;
	}
	let data = format!("data:image/png;base64,{}", STANDARD.encode(icon));
	Some((
		html
			.replacen("<head>", &policy, 1)
			.replacen(tag, &module, 1)
			.replace("/assets/janus-app-icon-256.png", &data),
		nonce,
	))
}

#[cfg(test)]
#[test]
fn isolated_document() {
	let index = r#"<head><script type="module"></script><img src="/assets/janus-app-icon-256.png">"#;
	let (first, nonce) = render(index, b"icon").unwrap();
	assert!(first.contains("default-src 'none'"));
	assert!(first.contains("data:image/png;base64,aWNvbg=="));
	assert!(first.contains(&format!("nonce=\"{nonce}\"")));
	assert_ne!(first, render(index, b"icon").unwrap().0);
	assert!(render("", b"icon").is_none());
}
