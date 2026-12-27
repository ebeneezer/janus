// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, select::Times};
use std::io::{self, Read, Write};

pub(super) fn copy(files: &mut Times, out: &mut tar::Builder<impl Write>, input: impl Read) -> Result<()> {
	let mut source = tar::Archive::new(io::BufReader::with_capacity(131072, input));
	for item in source.entries()? {
		let mut e = item?;
		let mut path = e.path_bytes().into_owned();
		let kind = e.header().entry_type();
		if kind.is_dir() && path.ends_with(b"/") {
			path.pop();
		}
		let Some((skip, _)) = files.get_mut(&path) else {
			continue;
		};
		if *skip > 0 {
			*skip -= 1;
			continue;
		}
		let (_, time) = files.remove(&path).unwrap();
		if !kind.is_file()
			&& (e.size() != 0
				|| !matches!(
					kind,
					tar::EntryType::Symlink
						| tar::EntryType::Directory
						| tar::EntryType::Fifo
						| tar::EntryType::Char
						| tar::EntryType::Block
				)) {
			return Err("unsupported item".into());
		}
		let mut header = e.header().clone();
		let mut fields = vec![("path", path.as_slice())];
		let link;
		let stamp;
		if kind.is_symlink() {
			link = e.link_name_bytes().ok_or("missing target")?.into_owned();
			fields.push(("linkpath", &link));
		}
		if kind.is_symlink() || kind.is_fifo() {
			stamp = time.ok_or("missing entry time")?.to_string();
			fields.push(("JANUS.mtime_ns", stamp.as_bytes()));
		}
		if let Some(ns) = time {
			header.set_mtime(ns.max(0) as u64 / 1000000000);
		}
		out.append_pax_extensions(fields)?;
		header.set_cksum();
		out.append(&header, &mut e)?;
	}
	io::copy(&mut source.into_inner(), &mut io::sink())?;
	Ok(())
}
