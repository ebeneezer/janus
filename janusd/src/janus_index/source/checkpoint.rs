// SPDX-License-Identifier: GPL-3.0-or-later
//! A name containing ".checkpoint" elsewhere is still a regular archive.
pub(super) fn skip(name: &str) -> bool {
	name.ends_with(".checkpoint")
		|| name
			.rsplit_once(".checkpoint.")
			.is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
#[test]
fn suffix_only() {
	assert!(skip("job.checkpoint"));
	assert!(skip("job.checkpoint.13"));
	assert!(!skip("job.checkpoint.2026.daily"));
	assert!(!skip("job.checkpoint.new"));
}
