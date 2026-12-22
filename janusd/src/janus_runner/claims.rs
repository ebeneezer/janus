// SPDX-License-Identifier: GPL-3.0-or-later
//! Reserve entire selected subtrees before the first transfer.
use super::{Duration, Meter, Mutex, Result};
use crate::janus_definition::Item;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

static HELD: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
pub(super) struct Claim(Vec<PathBuf>);
impl Claim {
	pub async fn reserve(root: &str, items: &[Item], m: &Meter) -> Result<Self> {
		let paths: Vec<_> = items.iter().map(|i| Path::new(root).join(&i.path)).collect();
		loop {
			m.check()?;
			{
				let mut used = HELD.lock().unwrap();
				if !paths
					.iter()
					.any(|path| used.iter().any(|p| p.starts_with(path) || path.starts_with(p)))
				{
					used.extend(paths.iter().cloned());
					return Ok(Self(paths));
				}
			}
			tokio::time::sleep(Duration::from_millis(120)).await;
		}
	}
}

impl Drop for Claim {
	fn drop(&mut self) {
		let mut used = HELD.lock().unwrap();
		for p in &self.0 {
			used.remove(p);
		}
	}
}
