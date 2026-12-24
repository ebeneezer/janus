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
	let token = a.catalog("repositories")["erase"][name].clone();
	let remove = |confirm: &V| a.expect("DELETE", REPOS, &json!({"name":name,"confirm":confirm}), 200);
	assert!(remove(&json!(name))["error"].is_string());
	assert!(remove(&token)["error"].as_str().unwrap().contains("tasks"));
	a.expect(
		"DELETE",
		&format!("{}?server=one&revision=1", entry("b")),
		&V::Null,
		204,
	);
	assert_eq!(remove(&token), json!({"removed":name}));
	assert!(!l.p(&format!("new/{name}")).exists());
	assert!(!l.p(&format!("exports/{name}.key")).exists());
	assert_eq!(
		l.sql("SELECT count(*) FROM catalog.repository WHERE name='Demo-1.2'"),
		"0"
	);
}
