// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(l: &Lab, a: &Node, name: &str) {
	let inventory = || a.catalog("repositories");
	let repos = inventory();
	let names = repos["repositories"].as_array().unwrap();
	assert!(names.len() == 2 && names.contains(&json!(name)) && names.contains(&json!("sample")));
	let repo = format!("new/{name}");
	let id = l.pin(&repo);
	let doc: toml::Value = toml::from_str(&l.config()).unwrap();
	assert_eq!(doc["repository_ids"][name].as_str(), Some(id.as_str()));
	assert!(
		l.text(&format!("exports/{name}.key"))
			.starts_with(&format!("BORG_KEY {id}"))
	);
	let config = l.text(&format!("{repo}/config"));
	assert!(config.contains("storage_quota = 2000000000"));
	assert!(config.contains("append_only = 1"));
	let result = decode(&l.borg(&["info", "--json", l.p(&repo).to_str().unwrap()]));
	assert_eq!(result["encryption"]["mode"], "repokey-blake2");
	l.write("src", "test backup");
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"backup","repo":name,"paths":[l.p("src")]}});
	a.put(&entry("b"), &task);
	a.run(&a.get(DEF)[0]);
	a.completed("b");
	until(25, || inventory()["metrics"][name]["files"] == 1);
}
