// SPDX-License-Identifier: GPL-3.0-or-later
//! Traverse in component order so both passes can be merged by raw path.
use super::{File, Meter, Path, Result};
use rustix::fs::Dir;
use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::Component};
mod open;
use open::entry;

pub(super) fn walk(
	paths: &[String],
	m: &Meter,
	transferring: bool,
	mut visit: impl FnMut(&Path, &mut File) -> Result<()>,
) -> Result<()> {
	'root: for path in paths {
		let mut fd = File::open("/")?;
		let mut rel = Path::new("").to_owned();
		for part in Path::new(path).strip_prefix("/")?.components() {
			let Component::Normal(n) = part else {
				return Err("Invalid path".into());
			};
			rel.push(n);
			match entry(&fd, n) {
				Ok(Some(f)) => fd = f,
				Ok(None) => continue 'root,
				Err(e) if transferring && e.kind() == std::io::ErrorKind::NotFound => continue 'root,
				Err(e) => return Err(e.into()),
			}
		}
		tree(&rel, &mut fd, m, &mut visit)?;
	}
	Ok(())
}

fn tree(path: &Path, fd: &mut File, m: &Meter, visit: &mut impl FnMut(&Path, &mut File) -> Result<()>) -> Result<()> {
	m.check()?;
	if !path.as_os_str().is_empty() {
		visit(path, fd)?;
	}
	if !fd.metadata()?.is_dir() {
		return Ok(());
	}
	let mut names = Vec::new();
	for row in Dir::read_from(&*fd)? {
		m.check()?;
		let row = row?;
		let bytes = row.file_name().to_bytes();
		if !matches!(bytes, b"." | b"..") {
			names.push(OsString::from_vec(bytes.to_vec()));
		}
	}
	names.sort_unstable();
	for n in names {
		match entry(fd, &n) {
			Ok(None) => continue,
			Ok(Some(mut child)) => tree(&path.join(n), &mut child, m, visit)?,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
			Err(e) => return Err(e.into()),
		}
	}
	Ok(())
}
