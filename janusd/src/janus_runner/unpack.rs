// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Meter, Result,
	output::{Leaf, Output},
};
use std::{
	fs,
	io::{Read, Write},
	os::unix::fs::OpenOptionsExt,
	path::Component,
	sync::atomic::Ordering::Relaxed,
};
pub fn entry<R: Read>(o: &mut Output, mut f: tar::Entry<R>, m: &Meter) -> Result<()> {
	let p = f.path()?.into_owned();
	if p.as_os_str().is_empty() || p.components().any(|c| !matches!(c, Component::Normal(_))) {
		return Err("Unsafe entry".into());
	}
	let kind = f.header().entry_type();
	if !kind.is_file() && f.size() != 0 {
		return Err("Invalid entry length".into());
	}
	if kind.is_dir() {
		if !o.folders.insert(p) {
			return Err("Duplicate folder".into());
		}
		return Ok(());
	}
	let tmp = o.dir.path().join(o.files.len().to_string());
	let device = kind.is_block_special() || kind.is_character_special();
	let leaf = if device {
		Leaf::device(f.header())?
	} else {
		Leaf::Staged(tmp.clone(), kind.is_fifo())
	};
	if o.files.insert(p, leaf).is_some() {
		return Err("Duplicate file".into());
	}
	if device {
		return Ok(());
	}
	if kind.is_symlink() || kind.is_fifo() {
		super::link::stage(&mut f, &tmp)?;
		m.files.fetch_add(1, Relaxed);
		return Ok(());
	}
	if !kind.is_file() {
		return Err("Unsupported entry type".into());
	}

	let mut file = fs::File::options().write(true).create_new(true).mode(0o600).open(tmp)?;
	let mut buf = [0u8; 131072];
	let mut copied = 0;
	loop {
		m.check()?;
		let n = f.read(&mut buf)?;
		if n == 0 {
			break;
		}
		file.write_all(&buf[..n])?;
		copied += n as u64;
		m.bytes.fetch_add(n as u64, Relaxed);
	}
	if copied != f.size() {
		return Err("Truncated file".into());
	}
	let stamp = std::time::UNIX_EPOCH
		.checked_add(std::time::Duration::from_secs(f.header().mtime()?))
		.ok_or("Invalid time")?;
	file.set_modified(stamp)?;
	file.sync_all()?;

	m.files.fetch_add(1, Relaxed);
	Ok(())
}
