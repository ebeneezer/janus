// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn prune(l: &Lab, a: &Node, name: &str) {
	let mut settings = a.get(HOST);
	let days = &mut settings["host"]["backup"]["prune_days"];
	assert_eq!(*days, 0);
	*days = json!(10);
	assert!(a.expect("PUT", HOST, &settings, 200).get("error").is_none());
	let root = l.base();
	let repos = [format!("{root}/repo"), format!("{root}/new/{name}")];
	for repo in &repos {
		for i in 1..=2 {
			l.borg(&[
				"create",
				"--timestamp",
				&format!("2001-01-0{i}T00:00:00"),
				&format!("{repo}::old{i}"),
				"src",
			]);
		}
	}
	l.write("wrong.toml", l.config().replace(&l.pin("repo"), &"0".repeat(64)));
	assert!(
		!l.daemon("one", "wrong.toml")
			.arg("--prune")
			.output()
			.unwrap()
			.status
			.success()
	);
	let names = |p: &str| String::from_utf8(l.borg(&["list", "--short", p])).unwrap();
	for p in &repos {
		assert!(names(p).lines().any(|x| x == "old1"));
	}
	l.admin("--check-prune");
	l.admin("--prune");
	for p in &repos {
		let left = names(p);
		assert!(
			!left.lines().any(|x| x == "old1") && left.lines().any(|x| x == "old2"),
			"{left}"
		);
	}
	assert_eq!(names(&repos[1]).lines().count(), 2);
}
