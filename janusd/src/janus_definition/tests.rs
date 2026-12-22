// SPDX-License-Identifier: GPL-3.0-or-later
use super::model::Definition;
use serde_json::{Value, json};

fn valid(v: &Value) -> bool {
	serde_json::from_value::<Definition>(v.clone()).is_ok_and(|d| d.valid(1234))
}
#[test]
fn one_target_many_repos() {
	let mut t = json!({"schema_version":1,"server":"one",
	 "action":{"kind":"restore","target":"/tmp/restore","items":[
	 {"repo":"a","generation":"31","origin":1,"path":"home","folder":true},
	 {"repo":"b","generation":"42","origin":1,"path":"boot/a","folder":false,"file":99,
	  "version":{"archive":"c".repeat(64),"started":"2026-12-01T00:00:00Z","ordinal":12}}
	]}});
	assert!(valid(&t));
	t["action"]["items"][0]["bytes"] = json!(15);
	t["action"]["items"][1]["bytes"] = json!(21);
	let task: Definition = serde_json::from_value(t.clone()).unwrap();
	let h = task.header("id");
	assert_eq!(h["planned"], 36);
	assert_eq!(h["repos"], json!(["a", "b"]));
	let a = t["action"]["items"][0].clone();
	t["action"]["items"][1]["server"] = json!("other");
	assert!(!valid(&t));
	t["action"]["items"][1] = a;
	assert!(!valid(&t));
	t["action"]["items"][1]["path"] = json!("boot");
	assert!(valid(&t));
	t["action"]["items"][1]["generation"] = json!("32");
	assert!(!valid(&t));
}
#[test]
fn schedule_and_paths() {
	let mut t = json!({"schema_version":1,"server":"one","start_ms":1235,"interval_minutes":15,
  "action":{"kind":"backup","repo":"a","paths":["/tmp/test","/opt/test"]}});
	assert!(valid(&t));
	t["start_ms"] = json!(1234);
	assert!(!valid(&t));
	t["start_ms"] = Value::Null;
	assert!(valid(&t));
	t["interval_minutes"] = json!(0);
	assert!(!valid(&t));
	t["interval_minutes"] = Value::Null;
	for p in ["", "relative", "/tmp/../other", "/opt/test"] {
		t["action"]["paths"][0] = json!(p);
		assert!(!valid(&t));
	}
}
