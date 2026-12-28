// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep a pinned descriptor while reading each entry.
use super::{File, Meter, Path, Result};
use std::{fs::Metadata, path::Component};
mod names;
mod open;
pub(super) use names::Directories;
use open::entry;
type Visit<'a> = dyn FnMut(&Path, &mut File, &Metadata) -> Result<()> + 'a;
pub(super) fn walk(
	paths: &[String],
	m: &Meter,
	transferring: bool,
	dirs: &mut Directories,
	mut visit: impl FnMut(&Path, &mut File, &Metadata) -> Result<()>,
) -> Result<()> {
	'root: for path in paths {
		let mut fd = File::open("/")?;
		let mut meta = fd.metadata()?;
		let mut rel = Path::new("").to_owned();
		for part in Path::new(path).strip_prefix("/")?.components() {
			let Component::Normal(n) = part else {
				return Err("Invalid path".into());
			};
			rel.push(n);
			match entry(&fd, n) {
				Ok(Some(pair)) => (fd, meta) = pair,
				Ok(None) => continue 'root,
				Err(e) if transferring && e.kind() == std::io::ErrorKind::NotFound => continue 'root,
				Err(e) => return Err(e.into()),
			}
		}
		tree(&rel, fd, meta, m, transferring, dirs, &mut visit)?;
	}
	Ok(())
}
fn tree(
	path: &Path,
	mut fd: File,
	meta: Metadata,
	m: &Meter,
	sending: bool,
	dirs: &mut Directories,
	visit: &mut Visit<'_>,
) -> Result<()> {
	m.check()?;
	if !path.as_os_str().is_empty() {
		visit(path, &mut fd, &meta)?;
	}
	if meta.is_dir() {
		for n in dirs.names(&fd, &meta, m, sending)?.iter() {
			match entry(&fd, n) {
				Ok(None) => continue,
				Ok(Some((child, s))) => tree(&path.join(n), child, s, m, sending, dirs, visit)?,
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
				Err(e) => return Err(e.into()),
			}
		}
	}
	Ok(())
}
