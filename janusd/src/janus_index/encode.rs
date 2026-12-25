// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Path, Result,
	source::{Archive, raw},
};
use rmpv::Value;
use std::collections::HashMap;
macro_rules! int {
	($v:expr) => {
		Some(&$v.to_be_bytes())
	};
}
macro_rules! opt {
	($v:expr) => {
		$v.map(|s| s.to_be_bytes()).as_ref().map(|b| b.as_slice())
	};
}
use delta::Blocks;
mod copy;
pub(super) mod fields;
mod start;
#[cfg(test)]
mod tests;
pub(super) use start::encode;
mod archive;
pub(super) use archive::stamp;
mod attrs;
mod blocks;
pub(super) use blocks::records;
pub(super) mod delta;
mod item;
pub(super) use item::imported_time;
mod payload;
pub(super) use payload::extent;
mod previous;
mod timestamp;
pub(super) use previous::Prior;
#[derive(serde::Deserialize)]
pub(super) struct Ids {
	repo: i32,
	origin: i32,
	pub archive: i32,
	version: i32,
	attr: i32,
	file: i32,
	block: i32,
	payload: i32,
	chunk: i32,
}
type Chunk = ([u8; 32], i32, Option<i32>);
struct Writer {
	id: Ids,
	out: copy::Files,
	attrs: HashMap<Vec<u8>, i32>,
	chunks: HashMap<Chunk, i32>,
	pos: i32,
	imported: bool,
	modern: bool,
}
fn advance(v: &mut i32) -> Result<i32> {
	*v = v.checked_add(1).ok_or("catalog overflow")?;
	Ok(*v)
}
pub(super) fn run(
	path: &Path,
	dir: Option<tempfile::TempDir>,
	hash: String,
	a: Archive,
	id: Ids,
	prior: Prior,
) -> Result<(i64, u64, u64)> {
	let first = id.version;
	let mut w = Writer {
		id,
		out: copy::Files::new(path)?,
		attrs: HashMap::new(),
		chunks: HashMap::new(),
		pos: 0,
		imported: a.imported,
		modern: a.dump.is_some(),
	};
	let reads = if let Some(work) = dir.as_ref().or(a.dump.as_ref()).filter(|_| !prior.identical(&a.chunks)) {
		w.decode(work.path(), &a.chunks, prior)?;
		a.chunks.len() as u64
	} else {
		for (_, block, _, _, count) in prior.0 {
			w.reference(block, count)?
		}
		0
	};
	if w.modern && w.pos == 0 {
		return Err("incomplete archive".into());
	}
	w.archive(&hash, a)?;
	w.out.finish()?;
	Ok((i64::from(w.pos), (w.id.version - first) as u64, reads))
}
