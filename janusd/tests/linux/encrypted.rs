// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
fn check(l: &Lab, a: &Node, name: &str) {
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
	assert!(config.contains("append_only = 0"));
	let result = decode(&l.borg(&["info", "--json", l.p(&repo).to_str().unwrap()]));
	assert_eq!(result["encryption"]["mode"], "repokey-blake2");
	l.write("src", "test backup");
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"backup","repo":name,"paths":[l.p("src")]}});
	a.put(&entry("b"), &task);
	a.run(&a.get(DEF)[0]);
	a.completed("b");
	until(25, || inventory()["metrics"][name]["files"] == 1);
}

#[test]
#[ignore = "private PostgreSQL and encrypted Borg 1.4"]
fn provision() {
	let l = managed::setup();
	let (_server, a) = l.pair();
	let name = "Demo-1.2";
	let original = l.text("repo/config");
	assert_eq!(a.catalog("repositories")["can_create"], true);
	symlink(l.p("repo"), l.p("new/exists")).unwrap();
	let create = |v: &str| a.post(REPOS, &json!({"name":v}));
	for bad in ["..", "test/sub", "sample", "SAMPLE", "exists", "bad?"] {
		assert!(create(bad).get("error").is_some());
	}
	policy::configure(&a);
	assert_eq!(create(name), json!({"name":name}));
	assert!(create(name).get("error").is_some());
	check(&l, &a, name);
	assert_eq!(l.text("repo/config"), original);
	retention::prune(&l, &a, name);
	maintenance::check(&l, &a, name);
	policy::remove(&l, &a, name);
}
