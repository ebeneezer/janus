// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BLOCK, BufRead, Read, io};
mod codecs;
pub(super) use codecs::{lz4, zstd};
struct Decoder<R, F> {
	source: R,
	decompress: F,
	packed: Vec<u8>,
	bytes: Vec<u8>,
	start: usize,
	end: usize,
}
impl<R, F> Decoder<R, F> {
	fn new(source: R, decompress: F) -> Self {
		Self {
			source,
			decompress,
			packed: vec![0; BLOCK],
			bytes: vec![0; BLOCK],
			start: 0,
			end: 0,
		}
	}
}
type Size = io::Result<usize>;
impl<R: Read, F: FnMut(&[u8], &mut [u8]) -> Size> Read for Decoder<R, F> {
	fn read(&mut self, b: &mut [u8]) -> Size {
		if b.is_empty() {
			return Ok(0);
		}
		let n = self.fill_buf()?.read(b)?;
		self.consume(n);
		Ok(n)
	}
}
impl<R: Read, F: FnMut(&[u8], &mut [u8]) -> Size> BufRead for Decoder<R, F> {
	fn consume(&mut self, n: usize) {
		self.start += n
	}
	fn fill_buf(&mut self) -> io::Result<&[u8]> {
		if self.start == self.end {
			let mut header = [0; 8];
			let got = self.source.read(&mut header)?;
			if got == 0 {
				return Ok(&[]);
			}
			self.source.read_exact(&mut header[got..])?;
			let (raw, stored) = header.split_at(4);
			let n = u32::from_be_bytes(raw.try_into().unwrap()) as usize;
			let m = u32::from_be_bytes(stored.try_into().unwrap()) as usize;
			if m == 0 || m > n || n > BLOCK {
				return Err(io::ErrorKind::InvalidData.into());
			}
			if m == n {
				self.source.read_exact(&mut self.bytes[..n])?
			} else {
				self.source.read_exact(&mut self.packed[..m])?;
				if (self.decompress)(&self.packed[..m], &mut self.bytes[..n])? != n {
					return Err(io::ErrorKind::InvalidData.into());
				}
			}
			self.start = 0;
			self.end = n;
		}
		Ok(&self.bytes[self.start..self.end])
	}
}
