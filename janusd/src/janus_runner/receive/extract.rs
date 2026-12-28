// SPDX-License-Identifier: GPL-3.0-or-later
//! Bound TAR extension buffering independently of the payload, then verify the exact Janus footer.
use super::{Meter, Output, Relaxed, Result, io};
use std::{cell::Cell, io::Read};

const METADATA: u64 = 16 << 20;

struct Bounded<'a, R>(R, &'a Cell<u64>);
impl<R: Read> Read for Bounded<'_, R> {
	fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
		let left = self.1.get();
		if left == 0 {
			return Err(io::Error::other("Excessive TAR metadata"));
		}
		let n = buf.len().min(left as usize);
		let used = self.0.read(&mut buf[..n])?;
		self.1.set(left - used as u64);
		Ok(used)
	}
}
pub(super) fn stage(input: impl Read, out: &mut Output, m: &Meter, count: usize, bytes: u64) -> Result<()> {
	let remaining = Cell::new(METADATA);
	let mut a = tar::Archive::new(Bounded(input, &remaining));
	for entry in a.entries()? {
		m.check()?;
		let entry = entry?;
		let size = entry.size();
		if out.count() >= count || size > bytes.saturating_sub(m.bytes.load(Relaxed)) {
			return Err("Excess restore data".into());
		}
		remaining.set(size.saturating_add(METADATA));
		super::super::unpack::entry(out, entry, m)?;
		if m.bytes.load(Relaxed) > bytes {
			return Err("Excess file bytes".into());
		}
	}
	// Archive consumed the first zero block. Require the second and a clean HTTP end.
	let mut tail = a.into_inner().0;
	let mut block = [0; 512];
	tail.read_exact(&mut block)?;
	if block != [0; 512] || tail.read(&mut block)? != 0 || count != out.count() || bytes != m.bytes.load(Relaxed) {
		return Err("Incomplete transfer".into());
	}
	Ok(())
}
