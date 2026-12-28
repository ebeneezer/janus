// SPDX-License-Identifier: GPL-3.0-or-later
//! Resolve archive hard links exclusively against regular files staged by this run.
use super::{
	Result,
	output::{Leaf, Output},
};
use rustix::{
	fs::{AtFlags, linkat},
	path::DecInt,
};
use std::{ffi::OsStr, io::Read, os::unix::ffi::OsStrExt, path::Path};

pub(super) fn hardlink(entry: &tar::Entry<impl Read>, out: &Output, index: usize) -> Result<u64> {
	let raw = entry.link_name_bytes().ok_or("Missing hard link target")?;
	let target = Path::new(OsStr::from_bytes(&raw));
	let Some(Leaf::File(source, size)) = out.files.get(target) else {
		return Err("Missing or invalid hard link source".into());
	};
	linkat(
		&out.stage,
		DecInt::new(*source),
		&out.stage,
		DecInt::new(index),
		AtFlags::empty(),
	)?;
	Ok(*size)
}
