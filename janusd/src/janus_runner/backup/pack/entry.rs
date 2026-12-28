// SPDX-License-Identifier: GPL-3.0-or-later
//! An announced file must supply its full payload, even when its source changes.
use super::{Meter, Path, Result, Stamp, Write};
use std::{
	fs::{File, Metadata},
	io::Read,
	os::unix::{ffi::OsStrExt, fs::MetadataExt},
	sync::atomic::Ordering::Relaxed,
};

pub(super) fn write(out: &mut impl Write, path: &Path, s: &Metadata, size: u64, flags: u32) -> Result<()> {
	let raw = path.as_os_str().as_bytes();
	for v in [u32::try_from(raw.len())?, s.mode() | flags, s.uid(), s.gid()] {
		out.write_all(&v.to_be_bytes())?;
	}
	let ns = s
		.mtime()
		.checked_mul(1_000_000_000)
		.and_then(|x| x.checked_add(s.mtime_nsec()))
		.ok_or("Unsupported timestamp.")?;
	out.write_all(&ns.to_be_bytes())?;
	out.write_all(&size.to_be_bytes())?;
	out.write_all(raw)?;
	if matches!(s.mode() & 0o170000, 0o020000 | 0o060000) {
		for n in [rustix::fs::major(s.rdev()), rustix::fs::minor(s.rdev())] {
			out.write_all(&n.to_be_bytes())?;
		}
	}
	Ok(())
}

pub(super) fn copy(
	out: &mut impl Write,
	fd: &mut File,
	buf: &mut [u8],
	m: &Meter,
	start: Stamp,
	meta: &Metadata,
) -> Result<bool> {
	if meta.is_dir() {
		return Ok(false);
	}
	if meta.is_symlink() {
		let link = rustix::fs::readlinkat(&*fd, "", Vec::new())?;
		let bytes = link.to_bytes();
		out.write_all(&u32::try_from(bytes.len())?.to_be_bytes())?;
		out.write_all(bytes)?;
	} else if meta.is_file() {
		let mut left = start.bytes;
		while left > 0 {
			m.check()?;
			let len = left.min(buf.len() as u64) as usize;
			fd.read_exact(&mut buf[..len])?;
			out.write_all(&buf[..len])?;
			left -= len as u64;
			m.bytes.fetch_add(len as u64, Relaxed);
		}
	}
	m.files.fetch_add(1, Relaxed);
	let end = fd.metadata()?;
	Ok(Stamp::new(&end, if end.is_file() { end.len() } else { 0 }) != start)
}
