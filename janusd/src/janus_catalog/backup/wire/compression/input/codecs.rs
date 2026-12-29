// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BufRead, Decoder, Read, io};
pub(in super::super) fn lz4<'a>(input: impl Read + 'a) -> Box<dyn BufRead + 'a> {
	Box::new(Decoder::new(input, |src: &[u8], dst: &mut [u8]| {
		lz4_flex::block::decompress_into(src, dst).map_err(io::Error::other)
	}))
}
pub(in super::super) fn zstd<'a>(input: impl Read + 'a) -> io::Result<Box<dyn BufRead + 'a>> {
	let mut codec = zstd::bulk::Decompressor::new()?;
	Ok(Box::new(Decoder::new(input, move |src: &[u8], dst: &mut [u8]| {
		if zstd::zstd_safe::find_frame_compressed_size(src) != Ok(src.len()) {
			return Err(io::ErrorKind::InvalidData.into());
		}
		codec.decompress_to_buffer(src, dst)
	})))
}
