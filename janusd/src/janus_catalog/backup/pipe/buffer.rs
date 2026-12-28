// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep Borg stdin open until the caller can terminate a failed import.
use super::{Result, frames};
use std::{
	io::{BufRead, BufWriter, Write},
	thread,
};
#[cfg(test)]
mod abort;
mod blocks;
#[cfg(test)]
mod tests;

const BLOCK: usize = 131072;
const COUNT: usize = 32;
type Counts = Result<(u64, u64)>;

pub(super) fn send(
	input: &mut impl BufRead,
	pipe: &mut (impl Write + Send),
	large: bool,
	abort: impl FnOnce(),
) -> Counts {
	if !large {
		if let Some(result) = queued(input, pipe, blocks::open(), abort) {
			return result;
		}
		tracing::info!("Borg input queue unavailable, using direct writes");
	}
	direct(input, pipe)
}

fn direct(input: &mut impl BufRead, pipe: &mut impl Write) -> Counts {
	let mut buffer = BufWriter::with_capacity(BLOCK, pipe);
	let result = frames::transfer(input, &mut buffer).and_then(|counts| {
		buffer.flush()?;
		Ok(counts)
	});
	let _ = buffer.into_parts();
	result
}

// None means preparation failed before consuming input. Never replay a partial stream.
fn queued(
	input: &mut impl BufRead,
	pipe: &mut (impl Write + Send),
	pool: Option<(blocks::Sink, blocks::Source)>,
	abort: impl FnOnce(),
) -> Option<Counts> {
	let (mut sink, source) = pool?;
	thread::scope(|scope| {
		let worker = thread::Builder::new()
			.spawn_scoped(scope, move || source.drain(pipe))
			.ok()?;
		tracing::info!(bytes = BLOCK * COUNT, "Borg input queue enabled");
		let result = frames::transfer(input, &mut sink).and_then(|counts| {
			sink.flush()?;
			Ok(counts)
		});
		if result.is_err() {
			// Unblock a pending write before waiting for the worker.
			abort();
		}
		drop(sink);
		Some(match worker.join() {
			Ok(Ok(())) => result,
			Ok(Err(error)) => result.and(Err(error.into())),
			Err(_) => result.and(Err("Borg input worker failed".into())),
		})
	})
}
