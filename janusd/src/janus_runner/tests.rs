// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Definition, schedule};
use chrono::DateTime;
use serde_json::json;
fn ms(s: &str) -> i64 {
	DateTime::parse_from_rfc3339(s).unwrap().timestamp_millis()
}
#[test]
fn next_event() {
	let mut d: Definition = serde_json::from_value(json!({"server":"one","schema_version":1,
 "action":{"kind":"backup","paths":["/foo"],"repo":"a"}}))
	.unwrap();
	let feb = ms("2028-02-01T16:00:00Z");
	assert_eq!(schedule::next(&d, feb, feb).unwrap(), None);
	d.interval_minutes = Some(120);
	assert_eq!(schedule::next(&d, feb, feb).unwrap(), Some(feb + 7200000));
	d.interval_minutes = None;
	for (rule, expected) in [
		(
			json!({"kind":"monthly","days":[29],"every":2,"at":"23:35","zone":"Asia/Bangkok"}),
			"2028-02-29T16:35:00Z",
		),
		(
			json!({"kind":"cron","expression":"0 17 1 * *","zone":"UTC"}),
			"2028-02-01T17:00:00Z",
		),
		(
			json!({"kind":"weekdays","days":[2,5],"at":"15:30","zone":"UTC"}),
			"2028-02-04T15:30:00Z",
		),
	] {
		d.calendar = Some(serde_json::from_value(rule).unwrap());
		assert_eq!(schedule::next(&d, feb, feb).unwrap(), Some(ms(expected)));
	}
}
#[test]
fn reject_link() {
	let scratch = tempfile::tempdir().unwrap();
	let path = scratch.path().join("link");
	std::os::unix::fs::symlink("/", &path).unwrap();
	assert!(super::target::base(&path).is_err());
}
