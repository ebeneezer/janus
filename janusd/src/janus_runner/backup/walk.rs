// SPDX-License-Identifier: GPL-3.0-or-later
use super::{File, Meter, Path, Result};
use rustix::fs::{self, AtFlags, Dir, FileType, Mode, OFlags as F};
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Component};

const FLAGS: F = F::RDONLY.union(F::CLOEXEC).union(F::NOFOLLOW).union(F::NONBLOCK);
pub(super) fn walk(paths: &[String], m: &Meter, mut visit: impl FnMut(&Path, &mut File) -> Result<()>) -> Result<()> {
	for path in paths {
		let mut fd = File::open("/")?;
		let mut rel = Path::new("").to_owned();
		for part in Path::new(path).strip_prefix("/")?.components() {
			let Component::Normal(n) = part else {
				return Err("Invalid path".into());
			};
			rel.push(n);
			fd = open(&fd, n)?;
		}
		tree(&rel, &mut fd, m, &mut visit)?;
	}
	Ok(())
}

fn open(dir: &File, n: &OsStr) -> Result<File> {
	let s = fs::statat(dir, n, AtFlags::SYMLINK_NOFOLLOW)?;
	let ty = FileType::from_raw_mode(s.st_mode);
	#[cfg(target_os = "linux")]
	if ty == FileType::Symlink {
		let f = File::from(fs::openat(dir, n, F::PATH | F::CLOEXEC | F::NOFOLLOW, Mode::empty())?);
		if !f.metadata()?.is_symlink() {
			return Err("Source changed".into());
		}
		return Ok(f);
	}
	if !matches!(ty, FileType::Directory | FileType::RegularFile) {
		return Err("Unsupported special file.".into());
	}
	let file = File::from(fs::openat(dir, n, FLAGS, Mode::empty())?);
	if !file.metadata()?.is_dir() && !file.metadata()?.is_file() {
		return Err("Source changed.".into());
	}
	Ok(file)
}
fn tree(path: &Path, fd: &mut File, m: &Meter, visit: &mut impl FnMut(&Path, &mut File) -> Result<()>) -> Result<()> {
	m.check()?;
	if !path.as_os_str().is_empty() {
		visit(path, fd)?
	}
	if fd.metadata()?.is_dir() {
		for row in Dir::read_from(&*fd)? {
			let row = row?;
			let bytes = row.file_name().to_bytes();
			if matches!(bytes, b"." | b"..") {
				continue;
			}
			let n = OsStr::from_bytes(bytes);
			tree(&path.join(n), &mut open(fd, n)?, m, visit)?;
		}
	}
	Ok(())
}
