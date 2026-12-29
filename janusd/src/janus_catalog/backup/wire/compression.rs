// SPDX-License-Identifier: GPL-3.0-or-later
//! One codec byte followed by the logical JNB4 stream. Compressed modes
//! use independent blocks with big-endian logical and stored u32 lengths.
//! Equal lengths mean literal bytes. The normal digest and HTTP EOF seal it.
use std::io::{self, BufRead, BufReader, Read, Write};
mod input;
mod output;

const BLOCK: usize = 131072;
/// Device preference for backup uploads. Independent of Borg storage policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub(crate) enum Compression {
	None = 0,
	Lz4 = 1,
	#[default]
	Zstd = 2,
}

impl Compression {
	/// Start a single upload. No compressor state is shared between requests.
	pub(crate) fn encode<'a>(self, mut out: impl Write + 'a) -> io::Result<Box<dyn Write + 'a>> {
		out.write_all(&[self as u8])?;
		match self {
			Self::None => Ok(Box::new(out)),
			Self::Lz4 => output::lz4(out),
			Self::Zstd => output::zstd(out),
		}
	}
}

/// Decode before interpreting paths, byte counts and the logical SHA-256.
pub(crate) fn decode<'a>(mut input: impl Read + 'a) -> io::Result<Box<dyn BufRead + 'a>> {
	let mut kind = [0];
	input.read_exact(&mut kind)?;
	match kind[0] {
		0 => Ok(Box::new(BufReader::with_capacity(BLOCK, input))),
		1 => Ok(input::lz4(input)),
		2 => input::zstd(input),
		_ => Err(io::ErrorKind::InvalidData.into()),
	}
}
