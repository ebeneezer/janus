// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, select::Times, stream};
use std::io::{self, Read, Write};
use tar::EntryType;

pub(super) fn copy(files: &mut Times, out: &mut tar::Builder<impl Write>, input: impl Read) -> Result<()> {
	let mut source = io::BufReader::with_capacity(131072, input);
	while let Some((mut h, m)) = stream::next(&mut source)? {
		let kind = h.entry_type();
		let name = h.path_bytes();
		let mut path = m.path.as_deref().unwrap_or(&name);
		if kind.is_dir()
			&& let Some(dir) = path.strip_suffix(b"/")
		{
			path = dir;
		}
		let n = h.entry_size()?;
		let Some(time) = files.take(path, kind.is_file()) else {
			stream::blocks(&mut source, &mut io::sink(), n)?;
			continue;
		};
		if !kind.is_file()
			&& (n != 0
				|| !matches!(
					kind,
					EntryType::Link
						| EntryType::Symlink
						| EntryType::Directory
						| EntryType::Fifo
						| EntryType::Char
						| EntryType::Block
				)) {
			return Err("unsupported item".into());
		}
		if kind.is_hard_link() {
			let target = h.link_name_bytes();
			let link = m.link.as_deref().or(target.as_deref()).ok_or("no original")?;
			if !files.original(link) {
				return Err("ambiguous hard link".into());
			}
		}
		if time.is_none() && (kind.is_fifo() || kind.is_symlink()) {
			return Err("missing time".into());
		}
		if let Some(ns) = time {
			let seconds = ns.max(0) as u64 / 1_000_000_000;
			if h.mtime()? != seconds {
				h.set_mtime(seconds);
				h.set_cksum();
			}
		}
		m.send(out, time)?;
		out.get_mut().write_all(h.as_bytes())?;
		stream::blocks(&mut source, out.get_mut(), n)?;
	}
	Ok(())
}
