// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, plan::Plan};
use std::collections::HashSet;

/// Archive ID, skip, exact path, byte count and modification time.
pub(super) type Occurrence = (String, i64, Vec<u8>, i64, Option<i64>);
impl Plan {
	/// Record a validated occurrence in its archive group.
	pub(super) fn push(&mut self, repo: &str, row: Occurrence) -> Result<()> {
		let (archive, skip, path, bytes, mtime) = row;
		if self.count >= 250000 || skip < 0 || path.is_empty() || path.contains(&0) {
			return Err("invalid restore selection".into());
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
	/// Borrow exact path bytes after all groups have been resolved.
	pub(super) fn check_paths(&self) -> Result<()> {
		let mut paths = HashSet::with_capacity(self.count);
		for (_, path, _) in self.groups.values().flatten() {
			if !paths.insert(path.as_slice()) {
				return Err("overlapping paths".into());
			}
		}
		Ok(())
	}
}

#[test]
fn rejects_overlapping_binary_paths_across_groups() {
	let mut plan = Plan::default();
	for (repo, archive, byte) in [("a", "1", 255), ("a", "2", 254), ("b", "3", 255)] {
		plan.check_paths().unwrap();
		plan.push(repo, (archive.into(), 0, vec![byte], 1, None)).unwrap();
	}
	assert_eq!(plan.check_paths().unwrap_err().to_string(), "overlapping paths");
}
