// SPDX-License-Identifier: GPL-3.0-or-later
use super::model::Definition;
use serde_json::json;

#[test]
fn calendar_roundtrip() {
	let mut task = json!({"schema_version":1,"server":"one",
 "action":{"kind":"backup","repo":"a","paths":["/srv"]}});
	for rule in [
		json!({"kind":"weekdays","days":[1,3,5],"at":"09:10","zone":"Asia/Bangkok"}),
		json!({"kind":"monthly","days":[1,15,31],"every":2,"at":"23:59","zone":"Europe/Berlin"}),
		json!({"kind":"cron","expression":"0 6 * * 1-5","zone":"UTC"}),
	] {
		task["calendar"] = rule.clone();
		let mut def = serde_json::from_value::<Definition>(task.clone()).unwrap();
		assert!(def.valid(0));
		assert_eq!(def.header("test")["calendar"], rule);
		def.interval_minutes = Some(30);
		assert!(!def.valid(0))
	}
}
#[test]
fn invalid_days_and_times() {
	for (days, at) in [
		(vec![], "00:00"),
		(vec![1, 1], "10:30"),
		(vec![8], "22:00"),
		(vec![1], "24:00"),
		(vec![5], "12:60"),
	] {
		assert!(
			!super::calendar::Calendar::Weekdays {
				days,
				at: at.into(),
				zone: "UTC".into()
			}
			.valid()
		)
	}
	for (days, every) in [(vec![1], 0), (vec![32], 1)] {
		assert!(
			!super::calendar::Calendar::Monthly {
				days,
				every,
				at: "12:00".into(),
				zone: "UTC".into()
			}
			.valid()
		)
	}
}
