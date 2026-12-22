// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Meter, Path, Result, walk};
use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;

pub(super) fn roots(paths: Vec<String>) -> Result<Vec<String>> {
	let allowed = std::env::var("JANUSD_BACKUP_ROOTS").unwrap_or_default();
	let mut result: Vec<String> = Vec::new();
	for s in paths.into_iter().collect::<std::collections::BTreeSet<_>>() {
		let p = Path::new(&s);
		if !p.is_absolute() || !allowed.split(':').any(|r| r.starts_with('/') && p.starts_with(r)) {
			return Err("Backup source outside configured roots.".into());
		}
		if result.iter().any(|dir| p.starts_with(dir)) {
			continue;
		}
		result.push(s);
	}
	Ok(result)
}

#[derive(Default, PartialEq)]
pub(super) struct Count {
	pub items: u64,
	pub bytes: u64,
}
impl Count {
	pub fn add(&mut self, stat: &Metadata) -> Result<u64> {
		self.items += 1;
		let n = if stat.is_dir() { 0 } else { stat.size() };
		self.bytes = self.bytes.checked_add(n).ok_or("Backup too large.")?;
		Ok(n)
	}
	pub fn scan(paths: &[String], m: &Meter) -> Result<Self> {
		let mut plan = Self::default();
		walk::walk(paths, m, |_, file| {
			plan.add(&file.metadata()?)?;
			Ok(())
		})?;
		if plan.items == 0 {
			return Err("Empty backup.".into());
		}
		Ok(plan)
	}
}
