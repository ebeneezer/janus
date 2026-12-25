// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(a: &Node) {
	let path = entry("a");
	let mut task = json!({"schema_version":1,"server":"one","start_ms":null,
 "action":{"kind":"backup","paths":["/srv"],"repo":"sample"}});
	for rule in [
		V::Null,
		json!({"kind":"weekdays","days":[1,3,5],"at":"07:45","zone":"Asia/Bangkok"}),
		json!({"kind":"monthly","days":[1,15,31],"at":"12:00","every":3,"zone":"UTC"}),
		json!({"kind":"cron","expression":"0,15,30,45 8-17 * * 1-5","zone":"Europe/Berlin"}),
	] {
		task["interval_minutes"] = if rule.is_null() { json!(60) } else { V::Null };
		if !rule.is_null() {
			task["calendar"] = rule.clone();
		}
		a.put(&path, &task);
		assert_eq!(a.get(&path), task);
		let rows = a.get(DEF);
		assert_eq!(rows.as_array().unwrap().len(), 1);
		assert_eq!(rows[0]["calendar"], rule);
		assert_eq!(rows[0]["interval_minutes"], task["interval_minutes"]);
		a.expect("PUT", &path, &task, 409);
		a.expect("DELETE", &path, &V::Null, 204);
	}
	a.put(&path, &task);
	let mut bad = task.clone();
	bad["interval_minutes"] = json!(30);
	a.expect("PUT", &path, &bad, 400);
	assert_eq!(a.get(&path), task);
	a.expect("DELETE", &path, &V::Null, 204);
	assert_eq!(a.get(DEF), json!([]));
	actions::check(a, &task);

	// No destination is configured. Only an actual run can report that failure.
	task["action"]["paths"] = json!(["/janus-test-missing"]);
	a.put(&path, &task);
	let edit = |r| format!("{path}?server=one&revision={r}");
	let now = || UNIX_EPOCH.elapsed().unwrap().as_millis();
	for (r, due) in [(1, Some(now() + 1200)), (2, None)] {
		task["start_ms"] = json!(due);
		a.put(&edit(r), &task);
		a.expect("PUT", &edit(r), &task, 409);
		if due.is_some() {
			assert_eq!(a.get(DEF)[0]["run"]["due"], task["start_ms"]);
		}
		until(3, || a.get(DEF)[0]["run"]["error"] == "Backup destination unavailable.");
		assert!(now() >= due.unwrap_or_default());
	}
	a.expect("DELETE", &path, &V::Null, 204);
}
