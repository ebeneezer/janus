// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg names the binary metadata files by ordinal and block ID on both series.
use super::Result;
use std::path::Path;
pub(super) fn collect(dir: &Path, log: &[u8]) -> Result<Vec<String>> {
	let mut lines = std::str::from_utf8(log)?.lines();
	if lines.next_back() != Some("Done.") {
		return Err("incomplete archive".into());
	}
	let mut chunks = Vec::new();
	for (i, row) in lines.enumerate() {
		let id = row
			.strip_prefix(&format!("Dumping {i:06}_"))
			.and_then(|s| s.strip_suffix(".items"))
			.ok_or("bad block name")?;
		if id.len() != 64 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
			return Err("bad block id".into());
		}
		let meta = dir.join(format!("{i:06}_{id}.items")).symlink_metadata()?;
		if !meta.is_file() || meta.len() == 0 || meta.len() > 64 << 20 {
			return Err("incomplete archive".into());
		}
		chunks.push(id.to_owned());
	}
	Ok(chunks)
}
