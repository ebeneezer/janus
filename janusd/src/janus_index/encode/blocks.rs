// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Writer, advance};
impl Writer {
	pub(super) fn reference(&mut self, block: i32, n: i32) -> Result<()> {
		self
			.out
			.archive_block
			.row(&[int!(self.id.archive), int!(self.pos), int!(block)])?;
		self.pos = self.pos.checked_add(n).ok_or("archive too large")?;
		Ok(())
	}
	pub(super) fn unpack(&mut self, h: Option<&[u8]>, data: &[u8], start: usize) -> Result<usize> {
		let mut rest = data.get(start..).ok_or("invalid range")?;
		let mut end = start;
		let mut n = 0i32;
		while !rest.is_empty() {
			let value = match rmpv::decode::read_value_with_max_depth(&mut rest, 64) {
				Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
				v => v?,
			};
			if n == 0 {
				advance(&mut self.id.block)?;
			}
			self.item(value, n)?;
			n += 1;
			end = data.len() - rest.len();
			if h.is_none() {
				break;
			}
		}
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
