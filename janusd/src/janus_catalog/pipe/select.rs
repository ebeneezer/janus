// SPDX-License-Identifier: GPL-3.0-or-later
//! Validate catalog ordinals and the archive ID before emitting any bytes.
use super::{Result, Rows, source::Source};
use std::{
	collections::HashMap,
	ffi::OsStr,
	io::{BufRead, BufReader},
};
mod occurrences;
pub(super) type Times = HashMap<Vec<u8>, (usize, Option<i64>)>;

pub(super) fn verify(s: &Source, target: &OsStr, rows: Rows) -> Result<Times> {
	let mut child = s
		.cmd("list")?
		.args(["--format", "{archiveid}{NUL}{path}{NUL}"])
		.arg(target)
		.spawn()?;
	let mut input = BufReader::new(child.stdout.take().unwrap());
	let mut tracker = occurrences::Tracker::new(rows);
	let mut id = Vec::new();
	let mut path = Vec::new();
	let mut i = 0;
	let checked = (|| -> Result<()> {
		while input.read_until(0, &mut id)? > 0 {
			if id.strip_suffix(&[0]) != Some(s.id.as_bytes())
				|| input.read_until(0, &mut path)? == 0
				|| path.pop() != Some(0)
			{
				return Err("invalid archive inventory".into());
			}
			tracker.record(i, &path)?;
			i += 1;
			id.clear();
			path.clear();
		}
		Ok(())
	})();
	if checked.is_err() {
		let _ = child.kill();
	}
	let status = child.wait()?;
	checked?;
	if !status.success() {
		return Err("incomplete inventory".into());
	}
	tracker.finish()
}
