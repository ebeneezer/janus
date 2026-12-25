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
		let source = f.take(if self.modern { "target" } else { "source" });
		let size = f.number("size");
		let [mt, ct, at, bt] = ["mtime", "ctime", "atime", "birthtime"].map(|k| f.timestamp(k, self.modern));
		let (mut mt, ct, at, bt) = (mt?, ct?, at?, bt?);
		if self.modern && mt.is_none() {
			return Err("missing mtime".into());
		}
		mt = imported_time(&mut f, self.imported, mt);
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

/// Restore the original Janus nanosecond timestamp and mask its transport marker.
pub(in crate::janus_index) fn imported_time(f: &mut Fields, imported: bool, mt: Option<i64>) -> Option<i64> {
	if imported
		&& let Some(ns) =
			f.0.iter()
				.find(|(k, _)| k.as_slice() == Some(b"user"))
				.and_then(|(_, v)| v.as_str()?.strip_prefix("JANUS.ns.")?.parse::<i64>().ok())
	{
		f.take("user");
		Some(ns)
	} else {
		mt
	}
}
