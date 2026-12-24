// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, header};
use std::io::{self, Read, Write};
fn get<const N: usize>(r: &mut impl Read) -> Result<[u8; N]> {
	let mut bytes = [0; N];
	r.read_exact(&mut bytes)?;
	Ok(bytes)
}
pub(super) fn text(n: u32, r: &mut impl Read) -> Result<Vec<u8>> {
	if !(1..=8192).contains(&n) {
		return Err("invalid length".into());
	}
	let mut s = vec![0; n as usize];
	r.read_exact(&mut s)?;
	if s.contains(&0) {
		return Err("invalid NUL".into());
	}
	Ok(s)
}
pub(super) fn transfer(r: &mut impl Read, w: &mut impl Write) -> Result<(u64, u64)> {
	let magic = get::<4>(r)?;
	let count = u64::from_be_bytes(get(r)?);
	let total = u64::from_be_bytes(get(r)?);
	if &magic != b"JNB1" || count == 0 {
		return Err("invalid backup".into());
	}
	let mut left = total;
	let mut files = 0;
	for _ in 0..count {
		let n = u32::from_be_bytes(get(r)?);
		let mode = u32::from_be_bytes(get(r)?);
		let uid = u32::from_be_bytes(get(r)?);
		let gid = u32::from_be_bytes(get(r)?);
		let ns = i64::from_be_bytes(get(r)?);
		let size = u64::from_be_bytes(get(r)?);
		left = left.checked_sub(size).ok_or("size overflow")?;
		let path = text(n, r)?;
		if path.split(|b| *b == b'/').any(|s| matches!(s, b"" | b"." | b"..")) {
			return Err("invalid path".into());
		}
		files += header::emit(w, r, &path, [mode, uid, gid], ns, size)?;
		if io::copy(&mut r.take(size), w)? != size {
			return Err("truncated file".into());
		}
		w.write_all(&[0; 512][..(size.wrapping_neg() % 512) as usize])?;
	}
	if left != 0 || &get::<4>(r)? != b"DONE" || r.read(&mut [0])? != 0 {
		return Err("incomplete backup".into());
	}
	w.write_all(&[0; 1024])?;
	Ok((files, total))
}
