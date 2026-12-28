// SPDX-License-Identifier: GPL-3.0-or-later
//! Each record fits in one block. The common path prefix may cross a block boundary.
use super::{Result, Stamp};
use std::collections::VecDeque;

const LIMIT: usize = 128 * 1024;
const HEADER: usize = 20;
#[derive(Default)]
pub(super) struct Rows {
	blocks: VecDeque<Vec<u8>>,
	offset: usize,
}

impl Rows {
	pub(super) fn push(&mut self, keep: u16, tail: &[u8], stamp: Stamp) -> Result<()> {
		let len = u16::try_from(tail.len())?;
		let size = HEADER + tail.len();
		if self.blocks.back().is_none_or(|b| b.len() + size > LIMIT) {
			let mut block = Vec::new();
			if !self.blocks.is_empty() {
				block.try_reserve_exact(LIMIT)?;
			}
			self.blocks.try_reserve(1)?;
			self.blocks.push_back(block);
		}
		let b = self.blocks.back_mut().expect("block just ensured");
		b.try_reserve(size)?;
		b.extend_from_slice(&keep.to_ne_bytes());
		b.extend_from_slice(&len.to_ne_bytes());
		b.extend_from_slice(&stamp.bytes.to_ne_bytes());
		b.extend_from_slice(&stamp.fingerprint.to_ne_bytes());
		b.extend_from_slice(tail);
		Ok(())
	}

	pub(super) fn pop(&mut self, name: &mut Vec<u8>) -> Option<Stamp> {
		let b = self.blocks.front()?;
		let mut row = &b[self.offset..];
		let keep = u16::from_ne_bytes(take(&mut row)) as usize;
		let len = u16::from_ne_bytes(take(&mut row)) as usize;
		let bytes = u64::from_ne_bytes(take(&mut row));
		let fingerprint = u64::from_ne_bytes(take(&mut row));
		name.truncate(keep);
		name.extend_from_slice(&row[..len]);
		self.offset += HEADER + len;
		if self.offset == b.len() {
			self.blocks.pop_front();
			self.offset = 0;
		}
		Some(Stamp { bytes, fingerprint })
	}
}

fn take<const N: usize>(row: &mut &[u8]) -> [u8; N] {
	let (field, rest) = row.split_first_chunk().expect("complete internal record");
	*row = rest;
	*field
}

#[cfg(test)]
mod tests;
