// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Group, Result, select, source::Source};
use std::io::{self, Write};
mod entries;
mod metadata;
mod pax;
mod stream;
pub(super) fn export(mut groups: Vec<Group>, v2: bool, out: impl Write) -> Result<()> {
	let cache = tempfile::tempdir()?;
	let rt = tokio::runtime::Handle::current();
	let mut tar = tar::Builder::new(io::BufWriter::with_capacity(131072, out));
	for group in groups.chunk_by_mut(|a, b| a.0 == b.0) {
		let source = Source::open(group, cache.path(), v2)?;
		for (_, id, rows) in group {
			let (mut child, patterns, stream) = source.export(id)?;
			let result = (|| -> Result<()> {
				let mut files = select::write(std::mem::take(rows), patterns)?;
				entries::copy(&mut files, &mut tar, stream)?;
				if !files.complete() {
					return Err("export incomplete".into());
				}
				Ok(())
			})();
			if let Err(e) = result {
				rt.block_on(child.cancel())?;
				return Err(e);
			}
			if !rt.block_on(child.finish())?.success() {
				return Err("Borg export failed".into());
			}
		}
		source.verify()?;
	}
	tar.into_inner()?.flush()?;
	Ok(())
}
#[cfg(test)]
mod tests;
