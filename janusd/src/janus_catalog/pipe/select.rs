// SPDX-License-Identifier: GPL-3.0-or-later
//! Full path matches use Borg's hash table. Quoted patterns never interpolate input.
use super::{Result, Rows};
use std::{
	collections::HashMap,
	io::{BufWriter, Write},
};
pub(super) type Times = HashMap<Vec<u8>, (i64, Option<i64>)>;

pub(super) fn write(rows: Rows, pipe: impl Write) -> Result<Times> {
	let mut out = BufWriter::with_capacity(65536, pipe);
	let mut files = Times::with_capacity(rows.len());
	for (skip, path, time) in rows {
		if let Ok(name) = std::str::from_utf8(&path)
			&& !name.contains(['\r', '\n'])
		{
			// clean_lines strips trailing spaces. The slash protects them until normpath.
			writeln!(out, "+ pf:{name}/")?;
		} else {
			out.write_all(b"+ re:\\A")?;
			for part in path.utf8_chunks() {
				for ch in part.valid().chars() {
					write!(out, "\\U{:08x}", ch as u32)?;
				}
				// Borg decodes arbitrary filename bytes using surrogateescape.
				for byte in part.invalid() {
					write!(out, "\\udc{byte:02x}")?;
				}
			}
			out.write_all(b"\\Z\n")?;
		}
		files.insert(path, (skip, time));
	}
	out.write_all(b"- re:.*\n")?;
	out.flush()?;
	Ok(files)
}
