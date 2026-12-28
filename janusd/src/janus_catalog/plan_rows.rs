// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, plan::Plan};
use std::collections::HashSet;

/// Archive ID, skip, exact path, byte count and modification time.
pub(super) type Occurrence = (String, i64, Vec<u8>, i64, Option<i64>);
impl Plan {
	/// Detect duplicate destination paths across archives, origins and repositories.
	pub(super) fn push(&mut self, paths: &mut HashSet<Vec<u8>>, repo: &str, row: Occurrence) -> Result<()> {
		let (archive, skip, path, bytes, mtime) = row;
		if self.count >= 250000 || skip < 0 || path.is_empty() || path.contains(&0) {
			return Err("invalid restore selection".into());
		}
		if !paths.insert(path.clone()) {
			return Err("overlapping paths".into());
		}
		self.count += 1;
		self.bytes = self.bytes.checked_add(u64::try_from(bytes)?).ok_or("size overflow")?;
		self
			.groups
			.entry((repo.to_owned(), archive))
			.or_default()
			.push((skip, path, mtime));
		Ok(())
	}
}
