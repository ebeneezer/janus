// SPDX-License-Identifier: GPL-3.0-or-later
//! Accept one bounded screenshot on the same installer pipe as a text ticket.
use super::reader;
use crate::BoxError;
use ::image::{ImageReader, Limits};
use std::io::{BufRead, BufReader, Cursor, Read, stdin};

pub(in super::super) fn read() -> Result<String, BoxError> {
	let mut input = BufReader::new(stdin().lock());
	if !matches!(input.fill_buf()?.first(), Some(0x89 | 0xff | b'R')) {
		let mut line = String::new();
		input.take(16386).read_line(&mut line)?;
		if !line.ends_with('\n') {
			return Err("incomplete invitation".into());
		}
		return Ok(line.trim().to_owned());
	}
	const MAX: u64 = 20 * 1024 * 1024;
	let mut data = Vec::new();
	input.take(MAX + 1).read_to_end(&mut data)?;
	if data.len() as u64 > MAX {
		return Err("image too large".into());
	}
	let mut decoder = ImageReader::new(Cursor::new(data)).with_guessed_format()?;
	let mut limits = Limits::default();
	limits.max_image_width = Some(16384);
	limits.max_image_height = Some(16384);
	limits.max_alloc = Some(200_000_000);
	decoder.limits(limits);
	let img = decoder.decode().map_err(|_| "invalid invitation image")?;
	let gray = if img.width().max(img.height()) > 2400 {
		img.thumbnail(2400, 2400).into_luma8()
	} else {
		img.into_luma8()
	};
	reader::decode(gray.width() as usize, gray.height() as usize, gray.into_raw())
		.ok_or_else(|| "expected one Janus invitation".into())
}
