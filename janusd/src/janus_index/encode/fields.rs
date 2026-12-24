// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value};
pub(super) struct Fields(pub Vec<(Value, Value)>);
impl Fields {
	pub fn take(&mut self, name: &str) -> Value {
		self
			.0
			.iter()
			.position(|(k, _)| k.as_slice() == Some(name.as_bytes()))
			.map_or(Value::Nil, |i| self.0.remove(i).1)
	}
	pub fn number(&mut self, name: &str) -> Option<i64> {
		let i = self.0.iter().position(|(k, _)| k.as_slice() == Some(name.as_bytes()))?;
		let v = &self.0[i].1;
		let n = if let Some(bytes) = v.as_slice() {
			let mut buf = if bytes.last().is_some_and(|b| b & 128 != 0) {
				[255; 8]
			} else {
				[0; 8]
			};
			buf.get_mut(..bytes.len())?.copy_from_slice(bytes);
			i64::from_le_bytes(buf)
		} else {
			v.as_i64()?
		};
		self.0.remove(i);
		Some(n)
	}
	pub fn pack(self) -> Result<Vec<u8>> {
		let mut b = Vec::new();
		rmpv::encode::write_value(&mut b, &Value::Map(self.0))?;
		Ok(b)
	}
}
