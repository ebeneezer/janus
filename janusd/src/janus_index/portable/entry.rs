// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Result, display,
	encode::{self, fields::Fields},
	paths, source,
};
use rmpv::Value;
mod doc;
mod payload;

pub(super) struct Entry {
	pub ordinal: i64,
	pub path: Vec<u8>,
	pub mode: Option<i64>,
	pub bytes: Option<i64>,
	pub mtime: Option<i64>,
	pub uid: Option<i64>,
	pub gid: Option<i64>,
	pub user: Option<String>,
	pub group: Option<String>,
	pub doc: String,
	pub meta: Vec<u8>,
}

impl Entry {
	pub fn decode(ordinal: i64, modern: bool, imported: bool, v: Value, raw: &[u8]) -> Result<Self> {
		let Value::Map(data) = v else {
			return Err("bad item".into());
		};
		let mut f = Fields(data);
		let path = f
			.take("path")
			.as_slice()
			.filter(|p| !p.is_empty())
			.ok_or("bad path")?
			.to_vec();
		let mut text = vec![paths::path(&path)];
		let bytes = payload::size(&mut f, modern, &mut text)?;
		let mtime = doc::times(&mut f, modern, imported, &mut text)?;
		let source = f.take(if modern { "target" } else { "source" });
		if let Some(s) = source.as_slice() {
			text.push(display(s));
		}
		text.push(source::hex(&f.pack()?));
		let [mode, uid, gid] = ["mode", "uid", "gid"].map(|k| f.number(k));
		let [user, group] = ["user", "group"].map(|k| f.take(k).as_slice().map(display));
		text.extend([mode, uid, gid].into_iter().flatten().map(|n| n.to_string()));
		text.extend([user.clone(), group.clone()].into_iter().flatten());
		doc::attrs(f, mode, &mut text)?;
		Ok(Self {
			ordinal,
			path,
			mode,
			bytes,
			mtime,
			uid,
			gid,
			user,
			group,
			doc: text.join("\n").to_lowercase(),
			meta: raw.to_vec(),
		})
	}
}
