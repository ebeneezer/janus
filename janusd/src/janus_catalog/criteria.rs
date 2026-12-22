// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Criteria {
	name: Option<String>,
	path: Option<String>,
	kind: Option<i32>,
	min: Option<i64>,
	max: Option<i64>,
	modified: Option<i64>,
	until: Option<i64>,
	saved: Option<i64>,
	before: Option<i64>,
	archive: Option<String>,
}
impl Criteria {
	pub fn archive_only(&self) -> bool {
		self.archive.is_some()
			&& self.name.is_none()
			&& self.path.is_none()
			&& self.kind.is_none()
			&& self.min.is_none()
			&& self.max.is_none()
			&& self.modified.is_none()
			&& self.until.is_none()
			&& self.saved.is_none()
			&& self.before.is_none()
	}
	pub fn valid(&self) -> bool {
		let ok = |s: &String| !s.is_empty() && s.len() <= 1024 && !s.contains('\0');
		self.name.as_ref().is_none_or(ok)
			&& self.path.as_ref().is_none_or(ok)
			&& self
				.archive
				.as_ref()
				.is_none_or(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
			&& self.kind.is_none_or(|v| matches!(v, 4 | 8 | 10))
			&& self.min.unwrap_or_default() >= 0
			&& self.min.unwrap_or_default() <= self.max.unwrap_or(i64::MAX)
			&& self.modified.zip(self.until).is_none_or(|(a, b)| a < b)
			&& self.saved.zip(self.before).is_none_or(|(a, b)| a < b)
	}
}
#[test]
fn ranges() {
	let mut c = Criteria {
		min: Some(100),
		max: Some(100),
		..Default::default()
	};
	assert!(c.valid());
	c.max = Some(99);
	assert!(!c.valid());
}
