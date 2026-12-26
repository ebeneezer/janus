// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
const HOME: &str = "127.0.0.1";
const SECOND: &str = "two/server.toml";

#[test]
#[ignore = "two isolated Janus replicas, OpenSSL and curl"]
fn remove_offline_and_reconnect() {
	let l = Lab::new();
	l.identities();
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let a = port();
	let b = port();
	for (name, file, peer, addr) in [("one", server::CONFIG, "two", &b), ("two", SECOND, "one", &a)] {
		l.write(file, format!("name='{name}'\n[clients]\nalice='{HOME}'\nbob='{HOME}'\n[replicas]\n{peer}='{addr}'\n[database]\nbackend='sqlite'\ncatalog='{}/{name}.sqlite3'\n",l.base()));
	}
	let s = l.start("one", server::CONFIG, a.clone(), false);
	let client = l.client("alice", "one", &s.addr);
	let stale = l.client("bob", "one", &s.addr);
	assert_eq!(stale.get(HOST)["host"]["name"], "one");
	assert!(allowed(&l, &s, "bob", HOME));
	let mut row = client.get(HOST);
	row["host"]["clients"].as_object_mut().unwrap().remove("bob");
	let mut saved = client.expect("PUT", HOST, &row, 200);
	assert!(saved.get("error").is_none(), "{saved}");
	assert!(!allowed(&l, &s, "bob", HOME));
	stale.bytes("GET", "api/client/hosts/one", None, 502);
	saved["host"]["clients"]["bob"] = json!("127.0.0.2");
	assert!(client.expect("PUT", HOST, &saved, 200)["error"].is_string());
	drop(s);
	let one = l.start("one", server::CONFIG, a, false);
	let two = l.start("two", SECOND, b.clone(), false);
	until(12, || !allowed(&l, &two, "bob", HOME));
	assert!(!allowed(&l, &one, "bob", HOME));
	drop(two);
	let two = l.start("two", SECOND, b, false);
	assert!(!allowed(&l, &two, "bob", HOME));
	for node in [&one, &two] {
		assert!(allowed(&l, node, "alice", HOME));
	}
}
