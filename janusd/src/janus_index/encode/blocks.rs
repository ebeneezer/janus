// SPDX-License-Identifier: GPL-3.0-or-later
use super::delta::Blocks;
use super::{Result, Writer, advance};
impl Blocks for Writer {
	fn reference(&mut self, block: i32, n: i32) -> Result<()> {
		self
			.out
			.archive_block
			.row(&[int!(self.id.archive), int!(self.pos), int!(block)])?;
		self.pos = self.pos.checked_add(n).ok_or("archive too large")?;
		Ok(())
	}
	fn unpack(&mut self, h: Option<&[u8]>, data: &[u8], start: usize) -> Result<usize> {
		let (end, n) = records(data, start, h.is_none(), |n, value, _| {
			if n == 0 {
				advance(&mut self.id.block)?;
			}
			self.item(value, n)
		})?;
		if n != 0 {
			let id = self.id.block;
			self.out.item_block.row(&[
				int!(id),
				int!(self.id.origin),
				h,
				int!(i32::try_from(start)?),
				int!(i32::try_from(end)?),
				int!(n),
				Some(&[u8::from(h.is_none())]),
			])?;
			self.reference(id, n)?;
		}
		Ok(end)
	}
}

/// Decode complete records while retaining their original byte slices.
pub(in crate::janus_index) fn records(
	data: &[u8],
	start: usize,
	one: bool,
	mut visit: impl FnMut(i32, rmpv::Value, &[u8]) -> Result<()>,
) -> Result<(usize, i32)> {
	let mut rest = data.get(start..).ok_or("invalid range")?;
	let mut end = start;
	let mut n = 0i32;
	while !rest.is_empty() {
		let value = match rmpv::decode::read_value_with_max_depth(&mut rest, 64) {
			Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
			v => v?,
		};
		let next = data.len() - rest.len();
		visit(n, value, &data[end..next])?;
		n += 1;
		end = next;
		if one {
			break;
		}
	}
	Ok((end, n))
}
