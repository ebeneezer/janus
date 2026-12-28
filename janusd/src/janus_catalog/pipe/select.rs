// SPDX-License-Identifier: GPL-3.0-or-later
//! Full path matches use Borg's hash table. Quoted patterns never interpolate input.
mod pattern;
use super::{Result, Rows};
use std::{
	collections::HashMap,
	io::{BufWriter, Write},
};
/// Pending occurrences and previously emitted regular files share one table.
pub(super) struct Times {
	files: HashMap<Vec<u8>, Slot>,
	remaining: usize,
}

enum Slot {
	Pending(i64, Option<i64>),
	Original,
}

const _: () = assert!(size_of::<Slot>() <= size_of::<(i64, Option<i64>)>());

/// Send Borg patterns and track the requested occurrences.
pub(super) fn write(rows: Rows, pipe: impl Write) -> Result<Times> {
	let mut out = BufWriter::with_capacity(65536, pipe);
	let mut files = HashMap::with_capacity(rows.len());
	for (skip, path, time) in rows {
		pattern::write(&mut out, &path)?;
		files.insert(path, Slot::Pending(skip, time));
	}
	out.write_all(b"- re:.*\n")?;
	out.flush()?;
	Ok(Times {
		remaining: files.len(),
		files,
	})
}

impl Times {
	/// Verify the link target still names the selected original.
	pub(super) fn original(&self, path: &[u8]) -> bool {
		matches!(self.files.get(path), Some(Slot::Original))
	}

	/// All requested occurrences have been seen.
	pub(super) fn complete(&self) -> bool {
		self.remaining == 0
	}

	/// Only the selected occurrence returns its optional timestamp.
	pub(super) fn take(&mut self, path: &[u8], regular: bool) -> Option<Option<i64>> {
		let slot = self.files.get_mut(path)?;
		match slot {
			Slot::Original => {
				self.files.remove(path);
				None
			}
			Slot::Pending(skip, _) if *skip > 0 => {
				*skip -= 1;
				None
			}
			Slot::Pending(_, time) => {
				let time = *time;
				self.remaining -= 1;
				if regular {
					*slot = Slot::Original;
				} else {
					self.files.remove(path);
				}
				Some(time)
			}
		}
	}
}
