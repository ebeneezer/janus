// SPDX-License-Identifier: GPL-3.0-or-later
use base64::{Engine, engine::general_purpose::STANDARD};

/// Require exactly one DER sequence. Trust and certificate validation remain
/// with the same TLS implementation that handles legacy invitations.
pub(super) fn pem(data: &[u8]) -> Option<String> {
	let size = match data {
		[0x30, n @ 1..=127, ..] => usize::from(*n) + 2,
		[0x30, 0x81, n @ 128..=255, ..] => usize::from(*n) + 3,
		[0x30, 0x82, a @ 1..=255, b, ..] => usize::from(u16::from_be_bytes([*a, *b])) + 4,
		_ => return None,
	};
	if size != data.len() {
		return None;
	}
	let mut out = String::from("-----BEGIN CERTIFICATE-----\n");
	for part in data.chunks(48) {
		STANDARD.encode_string(part, &mut out);
		out.push('\n');
	}
	out.push_str("-----END CERTIFICATE-----\n");
	Some(out)
}
