// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, frames::text};
use std::io::{Read, Write};
use tar::{Builder, EntryType, Header};

pub(super) fn emit(
	w: &mut impl Write,
	r: &mut impl Read,
	path: &[u8],
	[mode, uid, gid]: [u32; 3],
	ns: i64,
	size: u64,
) -> Result<u64> {
	let mut h = Header::new_gnu();
	let kind = match mode & 0o170000 {
		0o100000 => EntryType::Regular,
		0o040000 if size == 0 => EntryType::Directory,
		0o120000 if size == 0 => EntryType::Symlink,
		_ => return Err("invalid entry".into()),
	};
	let mut extra = Builder::new(Vec::new());
	let stamp = format!(
		"{}{}.{:09}",
		if ns < 0 { "-" } else { "" },
		ns.unsigned_abs() / 1000000000,
		ns.unsigned_abs() % 1000000000
	);
	let mut fields = vec![
		("hdrcharset", b"BINARY".as_slice()),
		("path", path),
		("mtime", stamp.as_bytes()),
	];
	let link;
	if kind.is_symlink() {
		let mut raw = [0; 4];
		r.read_exact(&mut raw)?;
		link = text(u32::from_be_bytes(raw), r)?;
		fields.push(("linkpath", &link));
	}
	extra.append_pax_extensions(fields)?;
	w.write_all(extra.get_ref())?;
	h.set_path("entry")?;
	h.set_entry_type(kind);
	h.set_mode(mode & 0o7777);
	h.set_uid(uid.into());
	h.set_gid(gid.into());
	h.set_size(size);
	h.set_mtime(ns.max(0) as u64 / 1000000000);
	// Borg 1.4 rounds PAX mtime through a double. Preserve the exact value too.
	h.set_username(&format!("JANUS.ns.{ns}"))?;
	h.set_cksum();
	w.write_all(h.as_bytes())?;
	Ok(u64::from(kind.is_file()))
}
