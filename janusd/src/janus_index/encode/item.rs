// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, Writer, advance, fields::Fields};
impl Writer {
	pub(super) fn item(&mut self, obj: Value, n: i32) -> Result<()> {
		let Value::Map(data) = obj else {
			return Err("bad item".into());
		};
		let mut f = Fields(data);
		let path = f.take("path");
		let file = advance(&mut self.id.file)?;
		let version = advance(&mut self.id.version)?;
		self.out.file_path.row(&[
			int!(file),
			int!(self.id.origin),
			Some(path.as_slice().ok_or("bad path")?),
		])?;
		let p = self.payload(&f.take("chunks"))?;
		let source = f.take("source");
		let [size, mut mt, ct, at, bt] = ["size", "mtime", "ctime", "atime", "birthtime"].map(|k| f.number(k));
		if self.imported
			&& let Some(ns) =
				f.0.iter()
					.find(|(k, _)| k.as_slice() == Some(b"user"))
					.and_then(|(_, v)| v.as_str()?.strip_prefix("JANUS.ns.")?.parse::<i64>().ok())
		{
			mt = Some(ns);
			f.take("user");
		}
		let attr = self.attributes(f)?;
		self.out.file_version.row(&[
			int!(version),
			int!(file),
			int!(attr),
			opt!(p),
			opt!(size),
			opt!(mt),
			opt!(ct),
			opt!(at),
			opt!(bt),
			source.as_slice(),
		])?;
		self.out.member.row(&[int!(self.id.block), int!(n), int!(version)])
	}
}
