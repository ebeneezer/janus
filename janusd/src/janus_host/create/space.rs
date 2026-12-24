// SPDX-License-Identifier: GPL-3.0-or-later
//! Count allocated filesystem blocks, excluding symbolic links.
use std::{collections::HashSet, fs, os::unix::fs::MetadataExt, path::Path};
pub(super) async fn used(root: &Path) -> Option<u64> {
	let mut dirs = vec![root.to_owned()];
	tokio::task::spawn_blocking(move || {
		let mut total = 0u64;
		let mut seen = HashSet::new();
		while let Some(p) = dirs.pop() {
			for item in fs::read_dir(p).ok()? {
				let item = item.ok()?;
				let m = item.metadata().ok()?;
				if m.is_dir() {
					dirs.push(item.path())
				}
				if m.is_file() && (m.nlink() == 1 || seen.insert((m.dev(), m.ino()))) {
					total = total.checked_add(m.blocks().checked_mul(512)?)?;
				}
			}
		}
		Some(total)
	})
	.await
	.ok()
	.flatten()
}
