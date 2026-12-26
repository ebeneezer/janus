// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Match changes independently of directory traversal order.
pub(super) fn items(l: &Lab, changes: &V, moved: u64, same: u64, before: u64, after: u64) {
	assert_eq!(changes["count"], 4);
	let items = changes["items"].as_array().unwrap();
	assert_eq!(items.len(), 4);
	for (name, kind, old, new) in [
		("old", "removed", Some(moved), None),
		("new", "added", None, Some(moved)),
		("changed", "modified", Some(before), Some(after)),
		("same", "modified", Some(same), Some(same)),
	] {
		let path = json!(l.p("src").join(name));
		assert!(
			items
				.iter()
				.any(|v| v["path"] == path && v["kind"] == kind && v["before"] == json!(old) && v["after"] == json!(new)),
			"{path}: {changes}"
		);
	}
}

/// Resolve the published origin through Janus and compare restored bytes.
pub(super) fn restore(l: &Lab, a: &Node, bytes: u64) {
	let archives = || {
		a.post(
			"catalog/read",
			&json!({"server":"one","repo":"sample","view":"archives"}),
		)
	};
	until(30, || archives()["items"][0].is_object());
	let list = archives();
	assert_eq!(list["items"].as_array().unwrap().len(), 1);
	let src = l.p("src");
	let path = src.strip_prefix("/").unwrap();
	let item = json!({"repo":"sample","generation":list["generation"],"origin":list["items"][0]["origin"],"path":path,"folder":true});
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"restore","items":[item],"target":l.p("out")}});
	a.put(&entry("b"), &task);
	a.arm();
	assert_eq!(a.completed("b")["bytes"], bytes);
	let out = l.p("out").join(path);
	assert_eq!(fs::read_dir(&out).unwrap().count(), 4);
	for name in ["new", "kept", "changed", "same"] {
		assert!(
			fs::read(src.join(name)).unwrap() == fs::read(out.join(name)).unwrap(),
			"{name}"
		);
	}
}
