// SPDX-License-Identifier: GPL-3.0-or-later
use std::{fs, path::Path};
pub(super) fn expired(marker: &Path, id: &str, cutoff: i64) -> bool {
	if marker.is_symlink() {
		return false;
	}
	let Ok(raw) = fs::read_to_string(marker) else {
		return false;
	};
	let Some((stamp, name)) = raw.trim_end().split_once(' ') else {
		return false;
	};
	if !super::valid(name) || !stamp.parse::<i64>().is_ok_and(|t| t > 0 && t <= cutoff) {
		return false;
	}
	let Some(root) = marker.parent() else { return false };
	let key = root.join(format!("{name}.key"));
	matches(&key, id)
}

pub(super) fn matches(key: &Path, id: &str) -> bool {
	key.symlink_metadata().is_ok_and(|m| m.is_file())
		&& fs::read_to_string(key).is_ok_and(|s| s.starts_with(&format!("BORG_KEY {id}\n")))
}
