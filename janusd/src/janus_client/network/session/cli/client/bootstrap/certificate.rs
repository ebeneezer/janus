// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn render(data: &str, first: bool) -> Result<String, BoxError> {
	if data.is_empty() && first {
		return Ok(String::new());
	}
	let der = STANDARD.decode(data)?;
	let hash = digest(&SHA256, &der);
	let sha = hash
		.as_ref()
		.iter()
		.map(|b| format!("{b:02X}"))
		.collect::<Vec<_>>()
		.join(":");
	let next = if first {
		"Return here after installation."
	} else {
		"Then open the Janus address from your administrator."
	};
	Ok(format!(
		r#"<p>Verify this SHA-256 fingerprint with your trusted installer before importing the Hive certificate.</p>
<code>{sha}</code>
<a download="Janus-CA.cer" href="data:application/pkix-cert;base64,{data}">Download Janus Certificate</a>
<p>Install Janus-CA.cer once as a trusted root for websites on this browser device. {next}</p>"#
	))
}
