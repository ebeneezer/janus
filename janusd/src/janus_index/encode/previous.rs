// SPDX-License-Identifier: GPL-3.0-or-later
use super::{HashMap, Result};
type Row = (Option<String>, i32, usize, usize, i32);
#[derive(serde::Deserialize, Default)]
pub(in crate::janus_index) struct Prior(pub(super) Vec<Row>);
pub(super) struct Index {
	pub blocks: HashMap<String, (i32, usize, usize, i32)>,
	pub edges: HashMap<(i32, i32), (i32, usize)>,
}
impl Prior {
	pub(in crate::janus_index) fn identical(&self, chunks: &[String]) -> bool {
		self.0.len() == chunks.len()
			&& self
				.0
				.iter()
				.zip(chunks)
				.all(|((key, _, start, _, _), hash)| *start == 0 && key.as_ref() == Some(hash))
	}
	pub(super) fn index(self) -> Result<Index> {
		let mut blocks = HashMap::new();
		let mut edges = HashMap::new();
		let mut last = None;
		let mut pending = None;
		for (key, id, start, end, n) in self.0 {
			if n < 1 || end <= start {
				return Err("bad previous block".into());
			}
			if let Some(h) = key {
				if blocks.insert(h, (id, start, end, n)).is_some() {
					blocks.clear();
					edges.clear();
					break;
				}
				if let (Some(a), Some(pair)) = (last, pending.take()) {
					edges.insert((a, id), pair);
				}
				last = Some(id);
			} else if n == 1 && start == 0 {
				pending = Some((id, end));
			}
		}
		Ok(Index { blocks, edges })
	}
}
