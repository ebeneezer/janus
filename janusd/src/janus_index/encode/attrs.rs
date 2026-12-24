// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, Writer, advance, fields::Fields};
impl Writer {
	pub(super) fn attributes(&mut self, mut f: Fields) -> Result<i32> {
		let raw = Fields(f.0.clone()).pack()?;
		if let Some(id) = self.attrs.get(&raw) {
			return Ok(*id);
		}
		let id = advance(&mut self.id.attr)?;
		match f.take("xattrs") {
			Value::Nil => {}
			Value::Map(entries) => {
				for (k, v) in entries {
					self.out.xattr.row(&[int!(id), k.as_slice(), v.as_slice()])?;
				}
			}
			_ => return Err("bad xattrs".into()),
		}
		let [mode, part] = ["mode", "part"].map(|k| f.number(k).map(i32::try_from).transpose());
		let [uid, gid, flags, dev] = ["uid", "gid", "bsdflags", "rdev"].map(|k| f.number(k));
		let [user, group, nfs, access, default, ext] =
			["user", "group", "acl_nfs4", "acl_access", "acl_default", "acl_extended"].map(|k| f.take(k));
		let master = f.take("hardlink_master").as_bool().map(u8::from);
		let other = (!f.0.is_empty()).then(|| f.pack()).transpose()?;
		self.out.attributes.row(&[
			int!(id),
			opt!(mode?),
			opt!(uid),
			opt!(gid),
			user.as_slice(),
			group.as_slice(),
			opt!(flags),
			opt!(dev),
			opt!(master),
			opt!(part?),
			nfs.as_slice(),
			access.as_slice(),
			default.as_slice(),
			ext.as_slice(),
			other.as_deref(),
			Some(&raw),
		])?;
		if self.attrs.len() >= 16384 {
			self.attrs.clear()
		}
		if raw.len() <= 4096 {
			self.attrs.insert(raw, id);
		}
		Ok(id)
	}
}
