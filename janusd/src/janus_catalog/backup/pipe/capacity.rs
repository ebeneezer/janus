// SPDX-License-Identifier: GPL-3.0-or-later
//! Best-effort sizing of the existing Borg stdin pipe, before the first write.
use nix::fcntl::{
	FcntlArg::{F_GETPIPE_SZ, F_SETPIPE_SZ},
	fcntl,
};
use std::os::fd::AsFd;

const TARGET: i32 = 4_194_304;
const FALLBACK: i32 = 1_048_576;

pub(super) fn grow(pipe: &impl AsFd) -> bool {
	match resize(pipe, TARGET).or_else(|_| resize(pipe, FALLBACK)) {
		Ok(bytes) => {
			tracing::info!(bytes, "Borg input pipe capacity");
			bytes >= TARGET
		}
		Err(error) => {
			tracing::debug!(%error, "keeping existing Borg input pipe capacity");
			false
		}
	}
}

fn resize(pipe: &impl AsFd, target: i32) -> nix::Result<i32> {
	let current = fcntl(pipe, F_GETPIPE_SZ)?;
	if current >= target {
		return Ok(current);
	}
	fcntl(pipe, F_SETPIPE_SZ(target))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn resize_borg_input() -> nix::Result<()> {
		let (reader, writer) = nix::unistd::pipe()?;
		let before = fcntl(&reader, F_GETPIPE_SZ)?;
		let (reference, _) = nix::unistd::pipe()?;
		let expected = fcntl(&reference, F_SETPIPE_SZ(TARGET))
			.or_else(|_| fcntl(&reference, F_SETPIPE_SZ(FALLBACK)))
			.unwrap_or(before);
		drop(reference);
		let large = grow(&writer);
		let actual = fcntl(&reader, F_GETPIPE_SZ)?;
		assert_eq!(actual, before.max(expected));
		assert_eq!(large, actual >= TARGET);
		assert_eq!(resize(&writer, 1)?, actual);
		assert_eq!(fcntl(&reader, F_GETPIPE_SZ)?, actual);
		Ok(())
	}

	#[test]
	fn rejected_growth_preserves_capacity() -> nix::Result<()> {
		let (reader, writer) = nix::unistd::pipe()?;
		let before = fcntl(&reader, F_GETPIPE_SZ)?;
		assert!(resize(&writer, i32::MAX).is_err());
		assert_eq!(fcntl(&reader, F_GETPIPE_SZ)?, before);
		Ok(())
	}
}
