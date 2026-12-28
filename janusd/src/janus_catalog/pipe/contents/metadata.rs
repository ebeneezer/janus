// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::io::Write;
use tar::{Builder, EntryType, Header};

#[derive(Default)]
pub(super) struct Meta {
	pub path: Option<Vec<u8>>,
	pub link: Option<Vec<u8>>,
	pub size: Option<u64>,
	pub uid: Option<u64>,
	pub gid: Option<u64>,
	pub fields: Vec<(String, String)>,
	pub omitted: bool,
	pub bytes: usize,
}
impl Meta {
	pub fn extend(&mut self, kind: EntryType, mut data: Vec<u8>) -> Result<()> {
		if kind.is_pax_local_extensions() {
			return self.parse(&data);
		}
		if data.last() == Some(&0) {
			data.pop();
		}
		if kind.is_gnu_longname() {
			self.path = Some(data);
		} else {
			self.link = Some(data);
		}
		Ok(())
	}

	pub fn apply(&self, h: &mut Header) {
		if let Some(n) = self.size {
			h.set_size(n);
		}
		if let Some(n) = self.uid {
			h.set_uid(n);
		}
		if let Some(n) = self.gid {
			h.set_gid(n);
		}
		if self.size.is_some() || self.uid.is_some() || self.gid.is_some() {
			h.set_cksum();
		}
	}

	pub fn send(&self, out: &mut Builder<impl Write>, time: Option<i64>) -> Result<()> {
		let stamp = time.map(|ns| ns.to_string());
		let date = stamp.as_deref().map(|s| ("JANUS.mtime_ns", s.as_bytes()));
		let omitted = self.omitted.then_some(("JANUS.omitted", b"1".as_slice()));
		out.append_pax_extensions(
			date
				.into_iter()
				.chain(omitted)
				.chain(self.fields.iter().map(|(k, v)| (k.as_str(), v.as_bytes()))),
		)?;
		for (kind, data) in [
			(EntryType::GNULongName, &self.path),
			(EntryType::GNULongLink, &self.link),
		] {
			if let Some(data) = data {
				let mut h = Header::new_gnu();
				h.set_entry_type(kind);
				h.set_size(data.len() as u64);
				h.set_cksum();
				out.append(&h, data.as_slice())?;
			}
		}
		Ok(())
	}
}
