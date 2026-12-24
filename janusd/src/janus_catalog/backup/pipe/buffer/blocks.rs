// SPDX-License-Identifier: GPL-3.0-or-later
//! The same bounded pool circulates between the encoder and the pipe writer.
use super::{BLOCK, COUNT};
use std::{
	io::{ErrorKind::BrokenPipe, Result, Write},
	sync::mpsc::{Receiver, SyncSender, sync_channel},
};
type Block = Vec<u8>;
pub(super) struct Sink {
	block: Block,
	ready: SyncSender<Block>,
	free: Receiver<Block>,
}
pub(super) struct Source {
	ready: Receiver<Block>,
	free: SyncSender<Block>,
}

pub(super) fn open() -> Option<(Sink, Source)> {
	let (tx, ready) = sync_channel(COUNT);
	let (free, rx) = sync_channel(COUNT);
	for _ in 0..COUNT {
		let mut block = Vec::new();
		block.try_reserve_exact(BLOCK).ok()?;
		free.send(block).ok()?;
	}
	Some((
		Sink {
			block: rx.recv().ok()?,
			ready: tx,
			free: rx,
		},
		Source { ready, free },
	))
}

impl Write for Sink {
	fn write(&mut self, data: &[u8]) -> Result<usize> {
		if self.block.len() == BLOCK {
			self.flush()?;
		}
		let n = data.len().min(BLOCK - self.block.len());
		self.block.extend_from_slice(&data[..n]);
		Ok(n)
	}
	fn flush(&mut self) -> Result<()> {
		if !self.block.is_empty() {
			self
				.ready
				.send(std::mem::take(&mut self.block))
				.map_err(|_| BrokenPipe)?;
			self.block = self.free.recv().map_err(|_| BrokenPipe)?;
		}
		Ok(())
	}
}

impl Source {
	pub(super) fn drain(self, pipe: &mut impl Write) -> Result<()> {
		for mut block in self.ready {
			pipe.write_all(&block)?;
			block.clear();
			let _ = self.free.send(block);
		}
		pipe.flush()
	}
}
