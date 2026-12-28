// SPDX-License-Identifier: GPL-3.0-or-later
//! Never apply security, trusted or system attributes from an archive.
use super::{Metadata, Result};
fn decode(s: &[u8]) -> Result<Vec<u8>> {
	if !s.len().is_multiple_of(2) {
		return Err("Invalid attribute encoding".into());
	}
	s.as_chunks::<2>()
		.0
		.iter()
		.map(|pair| Ok(u8::from_str_radix(std::str::from_utf8(pair)?, 16)?))
		.collect()
}
impl Metadata {
	pub(super) fn attribute(&mut self, key: &[u8], value: &[u8], size: &mut usize) -> Result<()> {
		*size += (key.len() + value.len()) / 2;
		if key.len() > 510 || value.len() > 131072 || *size > 1048576 {
			return Err("Excessive attribute size".into());
		}
		let name = decode(key)?;
		if !name.starts_with(b"user.") || name.len() == 5 || name.contains(&0) {
			self.omitted = true;
		} else {
			self.attrs.push((name, decode(value)?));
		}
		Ok(())
	}
	pub fn defer(&mut self, budget: &mut usize) {
		let needed = self.attrs.iter().map(|(k, v)| k.len() + v.len() + 48).sum::<usize>();
		if needed + *budget > 32 * 1024 * 1024 {
			self.attrs = Vec::new();
			self.omitted = true;
		} else {
			*budget += needed;
		}
	}
}
