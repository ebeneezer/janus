// SPDX-License-Identifier: GPL-3.0-or-later
use qrcode::{Color, EcLevel, QrCode};
use std::fmt::Write;

#[cfg(test)]
mod tests;

/// Paint only the invitation modules, leaving five white modules on every edge.
pub(super) fn page(ticket: &[u8], seconds: u64) -> Option<String> {
	if ticket.is_empty() || seconds == 0 {
		return None;
	}
	let qr = QrCode::new(ticket)
		.or_else(|_| QrCode::with_error_correction_level(ticket, EcLevel::L))
		.ok()?;
	let width = qr.width();
	let side = width + 10;
	let refresh = seconds.min(4);
	let hide = seconds.min(6);
	let mut html = format!(
		r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="refresh" content="{refresh}"><title>Janus</title>
<style>
html{{background:white;color-scheme:only light;forced-color-adjust:none}}
body{{margin:0;display:grid;place-items:center;height:100vh;height:100dvh}}
svg{{width:100vmin;width:100dvmin;animation:expire 0s {hide}s forwards}}
@keyframes expire{{to{{visibility:hidden}}}}
</style></head><body>
<svg role="img" aria-label="Janus Hive invitation" viewBox="-5 -5 {side} {side}" shape-rendering="crispEdges">
<path fill="black" d=""#
	);
	for y in 0..width {
		let mut x = 0;
		while x < width {
			if qr[(x, y)] == Color::Light {
				x += 1;
				continue;
			}
			let start = x;
			while x < width && qr[(x, y)] == Color::Dark {
				x += 1;
			}
			write!(html, "M{start} {y}h{}v1H{start}z", x - start).ok()?;
		}
	}
	html.push_str("\"/></svg></body></html>");
	Some(html)
}
