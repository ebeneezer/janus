// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

// Use one bounded snapshot. A provider cannot change the image between
// the dimensions check and decoding, even when it supplies a pipe.
pub(super) fn read<'a>(e: &mut Env<'a>, input: &JObject) -> Result<(JByteArray<'a>, i32), BoxError> {
	const LIMIT: i32 = 20 * 1024 * 1024;
	let bytes = JByteArray::new(e, (LIMIT + 1) as usize)?;
	let mut size = 0;
	while size <= LIMIT {
		let left = LIMIT + 1 - size;
		let n = e
			.call_method(
				input,
				jni_str!("read"),
				jni_sig!("([BII)I"),
				&[Object(&bytes), Int(size), Int(left)],
			)?
			.i()?;
		if n == -1 && size > 0 {
			return Ok((bytes, size));
		}
		if !(1..=left).contains(&n) {
			break;
		}
		size += n;
	}
	Err("invalid or oversized image".into())
}
