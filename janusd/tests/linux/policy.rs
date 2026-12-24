// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn configure(a: &Node) {
	let mut settings = a.get(HOST);
	let save = |v: &V| a.expect("PUT", HOST, v, 200);
	let opts = &mut settings["host"]["backup"];
	opts["compression"] = json!("zstd");
	opts["level"] = json!(23);
	opts["auto"] = json!(true);
	assert!(save(&settings).get("error").is_some());
	for (key, value) in [
		("level", 4),
		("quota_gb", 2),
		("parallel", 2),
		("purge_days", 30),
		("lock_seconds", 25),
		("idle_seconds", 90),
	] {
		settings["host"]["backup"][key] = json!(value);
	}
	assert_eq!(save(&settings)["host"]["backup"], settings["host"]["backup"]);
}
pub(super) fn remove(l: &Lab, a: &Node, name: &str) {
	let repo = format!("new/{name}");
	let pin = l.pin(&repo);
	let remove = |r: &str, c: &str| a.expect("DELETE", REPOS, &json!({"name":r,"confirm":c}), 200);
	assert!(remove("sample", "sample").get("error").is_some());
	assert!(remove(name, "wrong").get("error").is_some());
	assert!(remove(name, name)["error"].as_str().unwrap().contains("tasks"));
	a.expect(
		"DELETE",
		&format!("{}?server=one&revision=1", entry("b")),
		&V::Null,
		204,
	);
	assert_eq!(remove(name, name), json!({"removed":name}));
	assert!(
		!a.catalog("repositories")["repositories"]
			.as_array()
			.unwrap()
			.contains(&json!(name))
	);
	assert!(l.p(&format!("new/.trash/{pin}/config")).is_file());
	assert!(
		l.text(&format!("exports/trash-{pin}"))
			.trim()
			.ends_with(&format!(" {name}"))
	);
	assert!(!l.p(&repo).exists());
}
