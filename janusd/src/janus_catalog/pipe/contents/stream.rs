// SPDX-License-Identifier: GPL-3.0-or-later
//! Read GNU/PAX framing separately so arbitrary binary PAX values stay intact.
use super::{Result, metadata::Meta};
use std::io::{self, BufRead, Read, Write};
use tar::Header;

/// Copy whole payload blocks, including padding, without reassembling them.
pub(super) fn blocks(input: &mut impl BufRead, out: &mut impl Write, size: u64) -> Result<()> {
	let mut left = size.checked_add(511).ok_or("size overflow")? & !511;
	while left > 0 {
		let data = input.fill_buf()?;
		let n = data.len().min(left as usize);
		if n == 0 {
			return Err("truncated TAR".into());
		}
		out.write_all(&data[..n])?;
		input.consume(n);
		left -= n as u64;
	}
	Ok(())
}

pub(super) fn next(input: &mut impl Read) -> Result<Option<(Header, Meta)>> {
	let mut meta = Meta::default();
	let mut h = Header::new_gnu();
	for i in 0..4 {
		input.read_exact(h.as_mut_bytes())?;
		if h.as_bytes() == &[0; 512] && i == 0 {
			input.read_exact(h.as_mut_bytes())?;
			if h.as_bytes() != &[0; 512] {
				return Err("bad TAR footer".into());
			}
			io::copy(input, &mut io::sink())?;
			return Ok(None);
		}
		let bytes = h.as_bytes();
		let sum = bytes[..148]
			.iter()
			.chain(&bytes[156..])
			.map(|&b| u32::from(b))
			.sum::<u32>()
			+ 8 * 32;
		if h.cksum()? != sum {
			return Err("corrupt TAR header".into());
		}
		let kind = h.entry_type();
		if !kind.is_gnu_longname() && !kind.is_gnu_longlink() && !kind.is_pax_local_extensions() {
			meta.apply(&mut h);
			return Ok(Some((h, meta)));
		}
		let n = h.entry_size()?;
		if n > 4 << 20 {
			return Err("oversized TAR metadata".into());
		}
		let mut data = vec![0; n.next_multiple_of(512) as usize];
		input.read_exact(&mut data)?;
		data.truncate(n as usize);
		meta.extend(kind, data)?;
	}
	Err("extra TAR metadata".into())
}
