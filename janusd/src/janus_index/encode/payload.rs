// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, Writer, advance};
impl Writer {
	pub(super) fn payload(&mut self, chunks: &Value) -> Result<Option<i32>> {
		if chunks.is_nil() {
			return Ok(None);
		}
		let list = chunks.as_array().ok_or("bad extents")?;
		let p = advance(&mut self.id.payload)?;
		let (mut total, mut compressed) = (0i64, 0i64);
		for (j, c) in list.iter().enumerate() {
			let [digest, x, y] = c.as_array().ok_or("bad extent")?.as_slice() else {
				return Err("bad extent".into());
			};
			let size = i32::try_from(x.as_u64().ok_or("bad size")?)?;
			let stored = i32::try_from(y.as_u64().ok_or("bad size")?)?;
			total += i64::from(size);
			compressed += i64::from(stored);
			let h: [u8; 32] = digest.as_slice().ok_or("bad chunk")?.try_into()?;
			let key = (h, size, stored);
			let chunk = if let Some(id) = self.chunks.get(&key) {
				*id
			} else {
				let id = advance(&mut self.id.chunk)?;
				self
					.out
					.chunk
					.row(&[int!(id), int!(self.id.repo), Some(&h), int!(size), int!(stored)])?;
				if self.chunks.len() >= 65536 {
					self.chunks.clear()
				}
				self.chunks.insert(key, id);
				id
			};
			self.out.extent.row(&[int!(p), int!(i32::try_from(j)?), int!(chunk)])?;
		}
		self.out.payload.row(&[
			int!(p),
			int!(self.id.repo),
			int!(i32::try_from(list.len())?),
			int!(total),
			int!(compressed),
		])?;
		Ok(Some(p))
	}
}
