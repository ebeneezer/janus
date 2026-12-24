// SPDX-License-Identifier: GPL-3.0-or-later
//! An input error must interrupt the writer before joining it.
use super::{super::tests::frame, *};
use std::{io, sync::mpsc, time::Duration};

struct Blocked(mpsc::Receiver<()>);

impl Write for Blocked {
	fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
		self.0.recv_timeout(Duration::from_secs(3)).unwrap();
		Err(io::Error::new(io::ErrorKind::BrokenPipe, bytes.len().to_string()))
	}
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}
}

#[test]
fn invalid_stream_interrupts_pending_write_and_preserves_error() {
	let mut data = frame(b"entry");
	data.truncate(data.len() - 7);
	for offset in [12, 44] {
		data[offset..offset + 8].copy_from_slice(&(BLOCK as u64).to_be_bytes());
	}
	data.resize(data.len() + BLOCK, 0);
	data.extend(b"FAIL");
	let (tx, rx) = mpsc::channel();
	let failure = send(&mut data.as_slice(), &mut Blocked(rx), false, || tx.send(()).unwrap()).unwrap_err();
	assert_eq!(failure.to_string(), "incomplete backup");
}
