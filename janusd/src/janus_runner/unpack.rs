// SPDX-License-Identifier: GPL-3.0-or-later
//! Validate and stage each entry before exposing any final name.
mod file;
use super::{
	Meter, Result,
	output::{Leaf, Metadata, Output},
};
use rustix::{fs, path::DecInt};
use std::{ffi::OsStr, io::Read, os::unix::ffi::OsStrExt, path::Component, sync::atomic::Ordering::Relaxed};

pub fn entry(o: &mut Output, mut f: tar::Entry<impl Read>, m: &Meter) -> Result<()> {
	let p = f.path()?.into_owned();
	if p.as_os_str().is_empty() || p.components().any(|c| !matches!(c, Component::Normal(_))) {
		return Err("Unsafe entry".into());
	}
	let k = f.header().entry_type();
	if !k.is_file() && f.size() != 0 {
		return Err("Invalid entry length".into());
	}
	let meta = Metadata::read(&mut f)?;
	if k.is_dir() {
		return o.folder(p, meta);
	}
	m.recent.note(&p);
	let i = o.files.len();
	let leaf = if k.is_file() {
		file::stage(o, &mut f, m, &p, &meta, i)?;
		Leaf::File(i, f.size())
	} else if k.is_hard_link() {
		let size = super::link::hardlink(&f, o, i)?;
		m.bytes.fetch_add(size, Relaxed);
		Leaf::Other(i, false)
	} else {
		let item = if k.is_block_special() || k.is_character_special() {
			o.device(&p, f.header(), i)?
		} else if k.is_fifo() {
			fs::mkfifoat(&o.stage, DecInt::new(i), fs::Mode::from_raw_mode(meta.mode & 0o600))?;
			Leaf::Other(i, true)
		} else if k.is_symlink() {
			let text = f.link_name_bytes().ok_or("Missing link text")?;
			fs::symlinkat(OsStr::from_bytes(&text), &o.stage, DecInt::new(i))?;
			Leaf::Other(i, false)
		} else {
			return Err("Unsupported entry type".into());
		};
		if !matches!(item, Leaf::Skipped) {
			meta.special(&o.stage, i, &p, &mut o.report)?
		}
		item
	};
	if !matches!(leaf, Leaf::Skipped) {
		m.files.fetch_add(1, Relaxed);
	}
	if o.files.insert(p, leaf).is_some() {
		return Err("Duplicate file".into());
	}
	Ok(())
}
