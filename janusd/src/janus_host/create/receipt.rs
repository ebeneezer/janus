// SPDX-License-Identifier: GPL-3.0-or-later
use std::{fs, path::Path};
pub(super) fn expired(marker: &Path, id: &str, cutoff: i64) -> bool {
	if !marker.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() <= 128) {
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

pub(super) async fn export(
	mut cmd: tokio::process::Command,
	path: &Path,
	two: bool,
) -> super::Result<(String, Vec<u8>)> {
	cmd.args(["key", "export"]);
	if two {
		cmd.arg("-r");
	}
	let error = "Unable to export encrypted key.";
	let key = cmd.arg(path).arg("-").output().await.map_err(|_| error)?;
	let id = std::str::from_utf8(&key.stdout)
		.ok()
		.and_then(|s| s.lines().next())
		.and_then(|s| s.strip_prefix("BORG_KEY "))
		.ok_or(error)?;
	if !key.status.success() || super::scope::protected(path, two, id) != Ok(false) {
		return Err(error);
	}
	Ok((id.to_owned(), key.stdout))
}
