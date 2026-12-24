// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use serde_json::json;
#[test]
fn only_confirmed_mismatch() {
	let current = Versions::from([("ha".into(), "11".into())]);
	let draft = |n: &str| json!({"schema_version":1,"server":"one","marks":[[json!(["one","ha",n,1,"data"]).to_string(),{}]],"forms":[]});
	assert!(stale(&draft("1"), "one", &current));
	assert!(!stale(&draft("11"), "one", &current));
	assert!(!stale(&draft("1"), "two", &current));
	assert!(!stale(&draft("1"), "one", &Versions::new()));
	assert!(!stale(&draft(""), "one", &current));
	let mut body = draft("11");
	body["marks"]
		.as_array_mut()
		.unwrap()
		.push(draft("1")["marks"][0].clone());
	assert!(stale(&body, "one", &current));
	body["marks"] = json!([]);
	assert!(!stale(&body, "one", &current));
}
