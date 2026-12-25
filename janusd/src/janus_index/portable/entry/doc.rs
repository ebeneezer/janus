// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Fields, Result, Value, display, encode, source};

pub(super) fn times(f: &mut Fields, modern: bool, imported: bool, text: &mut Vec<String>) -> Result<Option<i64>> {
	let mt = f.timestamp("mtime", modern)?;
	if modern && mt.is_none() {
		return Err("missing mtime".into());
	}
	let mt = encode::imported_time(f, imported, mt);
	let ct = f.timestamp("ctime", modern)?;
	let at = f.timestamp("atime", modern)?;
	let bt = f.timestamp("birthtime", modern)?;
	for ns in [mt, ct, at, bt].into_iter().flatten() {
		text.push(ns.to_string());
		text.push(chrono::DateTime::from_timestamp_nanos(ns).naive_utc().to_string());
	}
	Ok(mt)
}

pub(super) fn attrs(mut f: Fields, mode: Option<i64>, text: &mut Vec<String>) -> Result<()> {
	if let Some(m) = mode {
		text.push(format!("{:04o}", m & 0o7777));
		text.push(
			match m >> 12 {
				8 => "file",
				10 => "symlink",
				1 => "fifo",
				2 => "character device",
				6 => "block device",
				12 => "socket",
				_ => "",
			}
			.into(),
		);
	}
	match f.take("xattrs") {
		Value::Nil => {}
		Value::Map(attrs) => {
			for (k, v) in attrs {
				if let Some(b) = k.as_slice() {
					text.push(display(b));
				}
				if let Some(b) = v.as_slice() {
					text.extend([display(b), source::hex(b)]);
				}
			}
		}
		_ => return Err("bad xattrs".into()),
	}
	for (_, v) in f.0 {
		text.push(v.as_slice().map(display).unwrap_or_else(|| v.to_string()));
	}
	Ok(())
}
