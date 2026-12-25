// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Prior, Result, raw};
use std::fs;
pub(in crate::janus_index) trait Blocks {
	fn reference(&mut self, block: i32, n: i32) -> Result<()>;
	fn unpack(&mut self, h: Option<&[u8]>, data: &[u8], start: usize) -> Result<usize>;
	fn decode(&mut self, dir: &Path, chunks: &[String], prior: Prior) -> Result<()> {
		let index = prior.index()?;
		let mut carry = Vec::new();
		let mut previous = None;
		for (i, h) in chunks.iter().enumerate() {
			let file = dir.join(format!("{i:06}_{h}.items"));
			if fs::metadata(&file)?.len() > 64 << 20 {
				return Err("oversize chunk".into());
			}
			let bytes = fs::read(file)?;
			let old = index.blocks.get(h).copied();
			let mut start = 0;
			if !carry.is_empty() {
				let len = carry.len();
				let pair = previous
					.take()
					.zip(old)
					.and_then(|(p, (b, o, _, _))| Some((index.edges.get(&(p, b))?, o)));
				if let Some((&(edge, n), _)) = pair.filter(|((_, n), o)| *n == len + *o && *o > 0) {
					self.reference(edge, 1)?;
					start = n - len;
				} else {
					carry.extend_from_slice(&bytes);
					let end = self.unpack(None, &carry, 0)?;
					if end == 0 && carry.len() <= 64 << 20 {
						continue;
					}
					if end <= len || end > 64 << 20 {
						return Err("bad boundary".into());
					}
					start = end - len;
				}
				carry.clear();
			}
			let end = if let Some((b, _, end, n)) = old.filter(|v| v.1 == start) {
				self.reference(b, n)?;
				previous = Some(b);
				end
			} else {
				previous = None;
				self.unpack(Some(&raw(h)?), &bytes, start)?
			};
			carry.extend_from_slice(bytes.get(end..).ok_or("invalid item bounds")?);
		}
		if !carry.is_empty() {
			return Err("truncated item".into());
		}
		Ok(())
	}
}
