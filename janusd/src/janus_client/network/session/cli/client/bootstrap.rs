// SPDX-License-Identifier: GPL-3.0-or-later
use super::BoxError;
use aws_lc_rs::digest::{SHA256, digest};
use base64::{Engine, engine::general_purpose::STANDARD};
pub(super) fn page(data: &str) -> Result<(), BoxError> {
	let der = STANDARD.decode(data)?;
	let hash = digest(&SHA256, &der);
	let sha = hash
		.as_ref()
		.iter()
		.map(|b| format!("{b:02X}"))
		.collect::<Vec<_>>()
		.join(":");
	println!(
		r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Janus · Browser setup</title>
<style>
body{{background:#141b19;color:#edf6f1;font:16px/1.5 system-ui;margin:0;padding:6vw}}
main{{margin:auto;max-width:28rem}}strong{{color:#56dabc;letter-spacing:.13em}}
h1{{line-height:1.2;font-size:1.7rem}}code{{display:block;overflow-wrap:anywhere;color:#b8cec7;margin:8px 0 24px}}
a{{display:block;text-align:center;background:#59dabe;color:#10231f;text-decoration:none;padding:12px;border-radius:8px;font-weight:650}}
</style>
<main><strong>JANUS</strong><h1>Trust this Hive</h1>
<p>Only install this root if you received this page from your administrator over a trusted channel. Verify the SHA-256 fingerprint before trusting it.</p>
<code>{sha}</code>
<a download="Janus-CA.cer" href="data:application/pkix-cert;base64,{data}">Download Janus Certificate</a>
<p>Install Janus-CA.cer once as a trusted root for websites on this browser device. Then open the Janus link from your administrator.</p></main></html>"#
	);
	Ok(())
}
