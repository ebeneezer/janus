// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, frames::text};
use crate::janus_catalog::backup::wire::options::{ATTRS, FIRST, LINK};
use std::io::{Read, Write};
use tar::{Builder, Header};
mod attrs;
mod kind;
mod links;
#[derive(Default)]
pub(super) struct Encoder {
	masters: Vec<Vec<u8>>,
	pax: Vec<u8>,
}
impl Encoder {
	pub(super) fn emit(
		&mut self,
		w: &mut impl Write,
		r: &mut impl Read,
		path: &[u8],
		[mode, uid, gid]: [u32; 3],
		ns: i64,
		size: u64,
	) -> Result<u64> {
		if mode & !(0o177777 | ATTRS | FIRST | LINK) != 0 {
			return Err("Invalid mode".into());
		}
		let mut h = Header::new_gnu();
		let mut kind = kind::decode(&mut h, r, mode, size)?;
		let target = links::target(&mut self.masters, r, path, mode, &mut kind, size)?;
		let attrs = if mode & ATTRS != 0 { attrs::read(r)? } else { Vec::new() };
		let stamp = format!(
			"{}{}.{:09}",
			if ns < 0 { "-" } else { "" },
			ns.unsigned_abs() / 1000000000,
			ns.unsigned_abs() % 1000000000
		);
		let fields = [
			("hdrcharset", b"BINARY".as_slice()),
			("path", path),
			("mtime", stamp.as_bytes()),
		];
		self.pax.clear();
		let mut extra = Builder::new(&mut self.pax);
		extra.append_pax_extensions(
			fields
				.into_iter()
				.chain(target.as_deref().map(|t| ("linkpath", t)))
				.chain(attrs.iter().map(|(k, v)| (k.as_str(), v.as_slice()))),
		)?;
		w.write_all(extra.get_ref())?;
		h.set_path("entry")?;
		h.set_entry_type(kind);
		h.set_mode(mode & 0o7777);
		h.set_uid(uid.into());
		h.set_gid(gid.into());
		h.set_size(size);
		h.set_mtime(ns.max(0) as u64 / 1000000000);
		h.set_username(&format!("JANUS.ns.{ns}"))?;
		h.set_cksum();
		w.write_all(h.as_bytes())?;
		Ok(u64::from(kind.is_file() || kind.is_hard_link()))
	}
}
