// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Archive, Result, Writer, raw};
use crate::janus_index::source::bytes;
use chrono::{DateTime, NaiveDateTime};
pub(in crate::janus_index) fn stamp(s: &str) -> Result<i64> {
	let utc = match DateTime::parse_from_rfc3339(s) {
		Ok(t) => t.timestamp_micros(),
		Err(_) => s.parse::<NaiveDateTime>()?.and_utc().timestamp_micros(),
	};
	Ok(utc)
}
impl Writer {
	pub(super) fn archive(&mut self, hash: &str, a: Archive) -> Result<()> {
		let m = a.meta;
		let start = m["time"].as_str().ok_or("missing archive timestamp")?;
		let end = m["time_end"].as_str().unwrap_or(start);
		let user = (!m["username"].is_null()).then(|| bytes(&m["username"])).transpose()?;
		let comment = if m["comment"].is_null() {
			vec![]
		} else {
			bytes(&m["comment"])?
		};
		self.out.archive.row(&[
			int!(self.id.archive),
			int!(self.id.origin),
			Some(&raw(hash)?),
			Some(a.name.as_bytes()),
			user.as_deref(),
			int!(stamp(start)? - 946684800000000i64),
			int!(stamp(end)? - 946684800000000i64),
			Some(&comment),
			opt!(m["nfiles"].as_i64()),
			opt!(m["size"].as_i64()),
			opt!(m["csize"].as_i64()),
			int!(self.pos),
			Some(&[0]),
		])
	}
}
