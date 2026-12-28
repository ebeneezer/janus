// SPDX-License-Identifier: GPL-3.0-or-later
//! JNB3 devices carry two big-endian numbers after the path, never a payload.
use super::{Header, Read, Result};
use tar::EntryType as T;
pub(super) fn decode(h: &mut Header, r: &mut impl Read, mode: u32, size: u64) -> Result<T> {
	let kind = mode & 0o170000;
	if kind != 0o100000 && size != 0 {
		return Err("Invalid special file length".into());
	}
	match kind {
		0o100000 => Ok(T::Regular),
		0o040000 => Ok(T::Directory),
		0o120000 => Ok(T::Symlink),
		0o010000 => Ok(T::Fifo),
		0o020000 | 0o060000 => {
			let mut n = [0u8; 4];
			r.read_exact(&mut n)?;
			let major = u32::from_be_bytes(n);
			r.read_exact(&mut n)?;
			let minor = u32::from_be_bytes(n);
			if major >= 4096 || minor >= 1 << 20 {
				return Err("Invalid device number".into());
			}
			h.set_device_major(major)?;
			h.set_device_minor(minor)?;
			Ok(if kind == 0o020000 { T::Char } else { T::Block })
		}
		_ => Err("invalid entry".into()),
	}
}
