// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg 2 stores MessagePack timestamps (extension -1). Keep every nanosecond.
use super::{Result, Value, fields::Fields};

impl Fields {
	pub(in crate::janus_index) fn timestamp(&mut self, name: &str, modern: bool) -> Result<Option<i64>> {
		if !modern {
			return Ok(self.number(name));
		}
		let value = self.take(name);
		match value {
			Value::Nil => Ok(None),
			Value::Ext(-1, b) => Ok(Some(nanos(&b)?)),
			_ => Err("invalid timestamp".into()),
		}
	}
}

fn nanos(b: &[u8]) -> Result<i64> {
	let (secs, frac) = match b.len() {
		4 => (i64::from(u32::from_be_bytes(b.try_into()?)), 0),
		8 => {
			let n = u64::from_be_bytes(b.try_into()?);
			((n & 0x3_ffff_ffff) as i64, (n >> 34) as u32)
		}
		12 => (
			i64::from_be_bytes(b[4..].try_into()?),
			u32::from_be_bytes(b[..4].try_into()?),
		),
		_ => return Err("invalid timestamp".into()),
	};
	if frac >= 1_000_000_000 {
		return Err("invalid timestamp".into());
	}
	Ok(i64::try_from(i128::from(secs) * 1_000_000_000 + i128::from(frac))?)
}
