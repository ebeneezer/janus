// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Read, Result, text};
use crate::janus_catalog::backup::wire::options::{FIRST, LINK};
use tar::EntryType;

pub(super) fn target(
	masters: &mut Vec<Vec<u8>>,
	r: &mut impl Read,
	path: &[u8],
	mode: u32,
	kind: &mut EntryType,
	size: u64,
) -> Result<Option<Vec<u8>>> {
	let flag = mode & (LINK | FIRST);
	if flag != 0 && !kind.is_file() {
		return Err("Invalid link type".into());
	}
	if flag == FIRST {
		masters.try_reserve(1)?;
		masters.push(path.to_owned());
	} else if flag != 0 {
		if flag != LINK || size != 0 {
			return Err("Invalid link".into());
		}
		let mut id = [0; 4];
		r.read_exact(&mut id)?;
		*kind = EntryType::Link;
		let p = masters.get(u32::from_be_bytes(id) as usize).ok_or("Missing source")?;
		if p == path {
			return Err("Self reference".into());
		}
		return Ok(Some(p.clone()));
	}
	if kind.is_symlink() {
		let mut len = [0; 4];
		r.read_exact(&mut len)?;
		return Ok(Some(text(u32::from_be_bytes(len), r)?));
	}
	Ok(None)
}
