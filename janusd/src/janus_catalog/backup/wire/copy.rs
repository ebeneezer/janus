// SPDX-License-Identifier: GPL-3.0-or-later
use super::Hashed;
use std::io::{self, BufRead, Write};

impl<T: BufRead> Hashed<T> {
	/// Hash the incoming buffer in place and hand its bytes straight to Borg's pipe.
	pub(crate) fn payload(&mut self, mut left: u64, w: &mut impl Write) -> io::Result<()> {
		while left != 0 {
			let buf = self.stream.fill_buf()?;
			if buf.is_empty() {
				return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated file"));
			}
			let n = left.min(buf.len() as u64) as usize;
			self.hash.update(&buf[..n]);
			w.write_all(&buf[..n])?;
			self.stream.consume(n);
			left -= n as u64;
		}
		Ok(())
	}
}
