// SPDX-License-Identifier: GPL-3.0-or-later
use chrono::{Datelike, NaiveDate};

pub(super) fn matches(field: &str, x: u32, top: u32) -> bool {
	field.split(',').any(|s| {
		let (base, step) = s.split_once('/').unwrap_or((s, "1"));
		let (lo, hi) = if base == "*" {
			(u32::from(top == 31 || top == 12), top)
		} else {
			let (a, b) = base.split_once('-').unwrap_or((base, base));
			(a.parse().unwrap_or(100), b.parse().unwrap_or(100))
		};
		let step = step.parse().unwrap_or(0u32);
		(lo..=hi).contains(&x) && step > 0 && (x - lo).is_multiple_of(step)
	})
}
pub(super) fn day(f: &[&str], d: NaiveDate) -> bool {
	let w = d.weekday().num_days_from_sunday();
	let dow = matches(f[4], w, 7) || (w == 0 && matches(f[4], 7, 7));
	let dom = matches(f[2], d.day(), 31);
	matches(f[3], d.month(), 12)
		&& if f[2] != "*" && f[4] != "*" {
			dow || dom
		} else {
			dow && dom
		}
}
#[test]
fn rules() {
	let d = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
	assert!(day(&["0", "0", "1", "*", "7"], d));
	assert!(day(&["0", "0", "*", "*", "0"], d));
	assert!(!day(&["0", "0", "*", "*", "1-5"], d));
	assert!(matches("*/15", 45, 59));
	assert!(!matches("*/15", 50, 59));
}
