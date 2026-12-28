// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Read, Result};
use crate::janus_catalog::backup::wire::options::{LIMIT, MAX_VALUE, allowed};

pub(super) fn read(r: &mut impl Read) -> Result<Vec<(String, Vec<u8>)>> {
	let mut n = [0; 4];
	r.read_exact(&mut n)?;
	let len = u32::from_be_bytes(n) as usize;
	if !(6..=LIMIT).contains(&len) {
		return Err("Invalid attribute size".into());
	}
	let mut list = Vec::new();
	let mut input = r.take(len as u64);
	while input.limit() > 0 {
		let mut k = [0];
		input.read_exact(&mut k)?;
		input.read_exact(&mut n)?;
		let size = u32::from_be_bytes(n) as usize;
		if size > MAX_VALUE {
			return Err("Invalid attribute length".into());
		}
		let mut key = vec![0; k[0] as usize];
		input.read_exact(&mut key)?;
		if !allowed(&key) {
			return Err("Invalid attribute name".into());
		}
		let mut v = vec![0; size];
		input.read_exact(&mut v)?;
		list.push((format!("SCHILY.xattr.{}", std::str::from_utf8(&key)?), v));
	}
	Ok(list)
}
