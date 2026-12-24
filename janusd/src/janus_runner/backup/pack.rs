// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Meter, Relaxed, Result, scan::Count, walk};
use std::{
	io::{BufWriter, Read, Write},
	os::unix::{ffi::OsStrExt, fs::MetadataExt},
};

pub(super) fn write(paths: Vec<String>, plan: Count, m: &Meter, stream: impl Write) -> Result<()> {
	let mut out = BufWriter::with_capacity(131072, stream);
	let mut buf = vec![0; 131072];
	let mut actual = Count::default();
	out.write_all(b"JNB1")?;
	out.write_all(&plan.items.to_be_bytes())?;
	out.write_all(&plan.bytes.to_be_bytes())?;
	walk::walk(&paths, m, |path, fd| {
		let raw = path.as_os_str().as_bytes();
		let s = fd.metadata()?;
		let size = actual.add(&s)?;
		for v in [u32::try_from(raw.len())?, s.mode(), s.uid(), s.gid()] {
			out.write_all(&v.to_be_bytes())?;
		}
		let ns = s
			.mtime()
			.checked_mul(1000000000)
			.and_then(|x| x.checked_add(s.mtime_nsec()))
			.ok_or("Unsupported timestamp.")?;
		out.write_all(&ns.to_be_bytes())?;
		out.write_all(&size.to_be_bytes())?;
		out.write_all(raw)?;
		if s.is_symlink() {
			let link = rustix::fs::readlinkat(&*fd, "", Vec::new())?;
			let bytes = link.to_bytes();
			out.write_all(&u32::try_from(bytes.len())?.to_be_bytes())?;
			out.write_all(bytes)?;
			m.files.fetch_add(1, Relaxed);
		} else if s.is_file() {
			let mut left = size;
			while left > 0 {
				m.check()?;
				let len = left.min(buf.len() as u64) as usize;
				fd.read_exact(&mut buf[..len])?;
				out.write_all(&buf[..len])?;
				left -= len as u64;
				m.bytes.fetch_add(len as u64, Relaxed);
			}
			let end = fd.metadata()?;
			if s.len() != end.len() || s.modified()? != end.modified()? {
				return Err("Backup source changed.".into());
			}
			m.files.fetch_add(1, Relaxed);
		}
		Ok(())
	})?;
	m.check()?;
	if plan != actual {
		return Err("Source tree changed during backup.".into());
	}
	out.write_all(b"DONE")?;
	out.flush()?;
	Ok(())
}
