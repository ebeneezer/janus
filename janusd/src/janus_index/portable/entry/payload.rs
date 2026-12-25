// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Fields, Result, Value, encode};
pub(super) fn size(f: &mut Fields, modern: bool, doc: &mut Vec<String>) -> Result<Option<i64>> {
	let stored = f.number("size");
	if let Some(n) = stored {
		doc.push(n.to_string());
	}
	let chunks = f.take("chunks");
	if chunks == Value::Nil {
		return Ok(stored);
	}
	let list = chunks.as_array().ok_or("bad extents")?;
	let (mut total, mut compressed) = (0i64, 0i64);
	for chunk in list {
		let (_, size, packed) = encode::extent(chunk, modern)?;
		total += i64::from(size);
		if let Some(n) = packed {
			compressed += i64::from(n);
		}
	}
	doc.extend([list.len().to_string(), total.to_string()]);
	if !modern {
		doc.push(compressed.to_string());
	}
	Ok(stored.or(Some(total)))
}
