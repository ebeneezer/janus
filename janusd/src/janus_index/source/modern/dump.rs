// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Archive, Result, Source, digest, metadata};

impl Source {
	pub(in crate::janus_index::source) async fn modern_header(&mut self, hash: &str) -> Result<Archive> {
		let meta = self.details.remove(hash).ok_or("inventory mismatch")?;
		let work = tempfile::tempdir_in(&self.dir)?;
		let log = self
			.modern_read(work.path(), &["debug", "dump-archive-items", &format!("aid:{hash}")])
			.await?;
		let mut lines = std::str::from_utf8(&log)?.lines();
		if lines.next_back() != Some("Done.") {
			return Err("incomplete archive".into());
		}
		let mut chunks = Vec::new();
		for (i, line) in lines.enumerate() {
			let id = line
				.strip_prefix(&format!("Dumping {i:06}_"))
				.and_then(|s| s.strip_suffix(".items"))
				.ok_or("incomplete archive")?;
			digest(id)?;
			let file = work.path().join(format!("{i:06}_{id}.items"));
			let data = file.symlink_metadata()?;
			if !data.is_file() || data.len() == 0 || data.len() > 64 << 20 {
				return Err("incomplete archive".into());
			}
			chunks.push(id.to_owned());
		}
		if chunks.is_empty() {
			return Err("incomplete archive".into());
		}
		metadata::header(meta, chunks, work)
	}
}
