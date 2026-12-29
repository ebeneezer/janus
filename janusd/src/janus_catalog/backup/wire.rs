// SPDX-License-Identifier: GPL-3.0-or-later
mod compression;
mod copy;
pub(crate) use compression::{Compression, Savings, decode};
pub(crate) mod options;
use aws_lc_rs::digest::{Context, SHA256};
use std::io::{Read, Result, Write};

/// On-wire format announced before admission.
pub(crate) const VERSION: &str = "JNB4";
pub(crate) fn offer(modern: bool) -> &'static str {
	if modern { "JNB4.pax" } else { "JNB4.basic" }
}

/// Hash exactly the bytes transferred before the JNB4 trailer.
pub(crate) struct Hashed<T> {
	stream: T,
	hash: Context,
}

impl<T> Hashed<T> {
	/// Start hashing before the magic bytes.
	pub(crate) fn new(stream: T) -> Self {
		Self {
			stream,
			hash: Context::new(&SHA256),
		}
	}

	/// Resume plain I/O after the zero path length, retaining the digest.
	pub(crate) fn finish(self) -> (T, [u8; 32]) {
		let mut digest = [0; 32];
		digest.copy_from_slice(self.hash.finish().as_ref());
		(self.stream, digest)
	}
}

impl<T: Read> Read for Hashed<T> {
	fn read(&mut self, bytes: &mut [u8]) -> Result<usize> {
		let n = self.stream.read(bytes)?;
		self.hash.update(&bytes[..n]);
		Ok(n)
	}
}

impl<T: Write> Write for Hashed<T> {
	fn write(&mut self, bytes: &[u8]) -> Result<usize> {
		let n = self.stream.write(bytes)?;
		self.hash.update(&bytes[..n]);
		Ok(n)
	}

	fn flush(&mut self) -> Result<()> {
		self.stream.flush()
	}
}

#[test]
fn short_io_hashes_only_transferred_bytes() {
	let mut out = [0u8; 3];
	let mut writer = Hashed::new(out.as_mut_slice());
	assert_eq!(writer.write(b"abcdef").unwrap(), 3);
	let (tail, written) = writer.finish();
	assert!(tail.is_empty());
	let mut input = Hashed::new(out.as_slice());
	let mut buf = [0; 6];
	assert_eq!(input.read(&mut buf).unwrap(), 3);
	let (rest, read) = input.finish();
	assert!(rest.is_empty());
	assert_eq!(written, read);
	assert_eq!(read.as_slice(), aws_lc_rs::digest::digest(&SHA256, b"abc").as_ref());
}
