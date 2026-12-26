// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn hive(&self, linked: bool) -> (Node, Node) {
		let a = port();
		let b = port();
		let mut one = format!("bind=\"{a}\"\n{}", self.settings("one"));
		if linked {
			one += &format!("[replicas]\ntwo=\"{b}\"\n");
		}
		self.write(server::CONFIG, one);
		self.write(
			"two/server.toml",
			format!("bind=\"{b}\"\n{}[replicas]\none=\"{a}\"\n", self.settings("two")),
		);
		(
			self.start("one", server::CONFIG, a, false),
			self.start("two", "two/server.toml", b, false),
		)
	}
}
#[test]
#[ignore = "requires PostgreSQL, OpenSSL and curl"]
fn replication_and_schedules() {
	let l = Lab::database();
	let (one, two) = l.hive(true);
	let a = l.client("alice", "one", &one.addr);
	let b = l.client("alice", "two", &two.addr);
	let c = l.client("bob", "one", &one.addr);
	let ca = a.hive_ca();
	assert_eq!(b.hive_ca(), ca);
	assert_eq!(c.hive_ca(), ca);
	let ws = "client/workspace";
	assert!(a.get(ws).is_null());
	for (from, to, theme) in [(&a, &b, "dark"), (&b, &a, "light")] {
		let layout = json!({"schema_version":1,"theme":theme,"left":300,"mid":365});
		from.put("cfg/janus-workspace", &layout);
		until(26, || to.get(ws) == layout);
		assert!(c.get(ws).is_null());
	}
	let draft = json!({"schema_version":1,"server":"one","marks":[],"forms":[]});
	let path = "client/draft?server=one";
	a.put(path, &draft);
	assert_eq!(a.get(path), draft);
	assert!(c.get(path).is_null());
	assert!(b.get("client/draft?server=two").is_null());
	a.put(path, &V::Null);
	assert!(a.get(path).is_null());
	schedules::check(&a);
}
