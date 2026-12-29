// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BLOCK, Savings, Write, io};
use lz4_flex::block;

struct Encoder<'a, W, F> {
	savings: &'a Savings,
	out: W,
	compress: F,
	buf: Vec<u8>,
}
pub(super) fn lz4<'a>(out: impl Write + 'a, savings: &'a Savings) -> io::Result<Box<dyn Write + 'a>> {
	let mut table = block::CompressTable::large();
	Ok(Box::new(Encoder {
		savings,
		out,
		compress: move |src: &[u8], dst: &mut [u8]| {
			block::compress_into_with_table(src, dst, &mut table).map_err(io::Error::other)
		},
		buf: vec![0; 8 + block::get_maximum_output_size(BLOCK)],
	}))
}
pub(super) fn zstd<'a>(out: impl Write + 'a, savings: &'a Savings) -> io::Result<Box<dyn Write + 'a>> {
	let mut codec = zstd::bulk::Compressor::new(1)?;
	Ok(Box::new(Encoder {
		savings,
		out,
		compress: move |src: &[u8], dst: &mut [u8]| codec.compress_to_buffer(src, dst),
		buf: vec![0; 8 + zstd::compress_bound(BLOCK)],
	}))
}

impl<W: Write, F: FnMut(&[u8], &mut [u8]) -> io::Result<usize>> Write for Encoder<'_, W, F> {
	fn write(&mut self, src: &[u8]) -> io::Result<usize> {
		let n = src.len().min(BLOCK);
		if n == 0 {
			return Ok(0);
		}
		let size = (self.compress)(&src[..n], &mut self.buf[8..])?;
		let stored = size.min(n);
		self.buf[..4].copy_from_slice(&(n as u32).to_be_bytes());
		self.buf[4..8].copy_from_slice(&(stored as u32).to_be_bytes());
		if stored == n {
			self.buf[8..8 + n].copy_from_slice(&src[..n])
		}
		self.out.write_all(&self.buf[..8 + stored])?;
		self.savings.record(n, stored);
		Ok(n)
	}
	fn flush(&mut self) -> io::Result<()> {
		self.out.flush()
	}
}

#[test]
fn compression_savings_weight_blocks_by_size() {
	let stats = Savings::default();
	assert_eq!(stats.factor(), None);
	stats.record(80, 80);
	assert_eq!(stats.factor(), Some(1.0));
	stats.record(20, 10);
	assert_eq!(stats.factor(), Some(1.1));
}
