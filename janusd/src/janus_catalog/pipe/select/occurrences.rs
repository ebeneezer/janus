// SPDX-License-Identifier: GPL-3.0-or-later
//! Track duplicate paths so that an ordinal selects the right tar occurrence.
use super::{Result, Rows, Times};
use std::collections::HashMap;

pub(super) fn display(p: &[u8]) -> Vec<u8> {
	let mut bytes = Vec::with_capacity(p.len());
	for chunk in p.utf8_chunks() {
		bytes.extend(chunk.valid().as_bytes());
		bytes.extend(std::iter::repeat_n(b'?', chunk.invalid().len()));
	}
	bytes
}
pub(super) struct Tracker {
	wanted: HashMap<i64, (Vec<u8>, Option<i64>)>,
	seen: HashMap<Vec<u8>, usize>,
	pub times: Times,
}
impl Tracker {
	pub fn new(rows: Rows) -> Self {
		let seen = rows.iter().map(|(_, p, _)| (display(p), 0)).collect();
		Self {
			wanted: rows.into_iter().map(|(i, p, t)| (i, (p, t))).collect(),
			seen,
			times: Times::new(),
		}
	}
	pub fn record(&mut self, i: i64, name: &[u8]) -> Result<()> {
		if let Some((p, t)) = self.wanted.remove(&i) {
			if display(&p) != name || self.times.insert(p, (self.seen[name], t)).is_some() {
				return Err("invalid archive selection".into());
			}
		}
		if let Some(n) = self.seen.get_mut(name) {
			*n += 1;
		}
		Ok(())
	}
	pub fn finish(self) -> Result<Times> {
		if !self.wanted.is_empty() {
			return Err("incomplete inventory".into());
		}
		for path in self.times.keys() {
			if std::str::from_utf8(path).is_err() && self.seen[&display(path)] != 1 {
				return Err("ambiguous byte path".into());
			}
		}
		Ok(self.times)
	}
}
