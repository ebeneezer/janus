// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Archive, Result, Source, metadata};

impl Source {
	pub(in crate::janus_index::source) async fn modern_header(&mut self, hash: &str) -> Result<Archive> {
		let meta = self.details.remove(hash).ok_or("inventory mismatch")?;
		let work = tempfile::tempdir_in(&self.dir)?;
		let log = self
			.modern_read(work.path(), &["debug", "dump-archive-items", &format!("aid:{hash}")])
			.await?;
		let chunks = super::super::blocks::collect(work.path(), &log)?;
		if chunks.is_empty() {
			return Err("incomplete archive".into());
		}
		metadata::header(meta, chunks, work)
	}
}
