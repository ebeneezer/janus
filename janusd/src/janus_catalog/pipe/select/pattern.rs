// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Write};

/// Write an exact match, preserving non-UTF-8 paths and trailing spaces.
pub(super) fn write(out: &mut impl Write, path: &[u8]) -> Result<()> {
	if let Ok(name) = std::str::from_utf8(path)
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
	Ok(())
}
