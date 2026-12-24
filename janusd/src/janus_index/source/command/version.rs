// SPDX-License-Identifier: GPL-3.0-or-later
pub(super) fn supported(info: &[u8], modern: bool) -> bool {
	let Some(version) = std::str::from_utf8(info)
		.ok()
		.and_then(|s| s.lines().find_map(|line| line.strip_prefix("borgbackup version ")))
	else {
		return false;
	};
	if modern {
		return version == "2.0.0b25";
	}
	use janusd::janus_borg::{BorgSeries, series_from_version_string};
	series_from_version_string(&format!("borg {version}")) == Some(BorgSeries::V1_4)
}

#[test]
fn version_from_inventory() {
	assert!(supported(b"borgbackup version 1.4.0\n", false));
	assert!(supported(b"borgbackup version 2.0.0b25\n", true));
	assert!(!supported(b"borgbackup version 2.0.0b25\n", false));
	assert!(!supported(b"borgbackup version 1.4.", false));
	assert!(!supported(b"", false));
}
