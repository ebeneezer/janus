// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Meter, Path, Result, walk};
use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;

pub(super) fn roots(paths: Vec<String>) -> Result<Vec<String>> {
	let allowed = crate::janus_client::roots(true);
	let mut result: Vec<String> = Vec::new();
	let ordered: std::collections::BTreeSet<std::path::PathBuf> =
		paths.iter().map(|s| Path::new(s).components().collect()).collect();
	for p in ordered {
		if !p.is_absolute() || !allowed.split(':').any(|r| r.starts_with('/') && p.starts_with(r)) {
			return Err("Backup source outside configured roots.".into());
		}
		// Component ordering keeps all descendants together, including repeated slashes.
		if result.last().is_none_or(|dir| !p.starts_with(dir)) {
			result.push(p.into_os_string().into_string().map_err(|_| "Invalid path")?);
		}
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
		self.items = self.items.checked_add(1).ok_or("Too many entries.")?;
		let n = if stat.is_file() { stat.size() } else { 0 };
		self.bytes = self.bytes.checked_add(n).ok_or("Backup too large.")?;
		Ok(n)
	}
	pub fn scan(paths: &[String], m: &Meter) -> Result<Self> {
		let mut plan = Self::default();
		walk::walk(paths, m, false, |_, file| {
			plan.add(&file.metadata()?)?;
			Ok(())
		})?;
		if plan.items == 0 {
			return Err("Empty backup.".into());
		}
		Ok(plan)
	}
}
