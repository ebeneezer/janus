// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value};
pub(in crate::janus_index) fn hex(raw: &[u8]) -> String {
	use std::fmt::Write;
	raw.iter().fold(String::with_capacity(2 * raw.len()), |mut s, b| {
		let _ = write!(s, "{b:02x}");
		s
	})
}
pub(in crate::janus_index) fn raw(s: &str) -> Result<Vec<u8>> {
	if !s.is_ascii() || !s.len().is_multiple_of(2) {
		return Err("invalid hex".into());
	}
	(0..s.len())
		.step_by(2)
		.map(|i| Ok(u8::from_str_radix(&s[i..i + 2], 16)?))
		.collect()
}
pub(in crate::janus_index) fn bytes(v: &Value) -> Result<Vec<u8>> {
	let text = v.as_str().ok_or("invalid archive value")?;
	match text.strip_prefix('\x7f') {
		Some(x) => raw(x),
		None => Ok(text.as_bytes().to_vec()),
	}
}
pub(super) fn id(v: &Value) -> Result<String> {
	let b = bytes(v)?;
	if b.len() != 32 {
		return Err("invalid digest".into());
	}
	Ok(hex(&b))
}
