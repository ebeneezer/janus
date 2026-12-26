// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
#[ignore = "loopback mTLS, SQLite, Borg and curl"]
fn stale_replica_after_restart() {
	let l = Lab::new();
	l.identities();
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let ip = "127.0.0.1";
	let a = port();
	let b = port();
	let config = |name: &str, peer: &str, addr: &str| {
		format!(
			"name='{name}'\n[clients]\nalice='{ip}'\nbob='{ip}'\n[replicas]\n{peer}='{addr}'\n[database]\nbackend='sqlite'\ncatalog='{}/{name}.sqlite3'\n",
			l.base()
		)
	};
	l.write(server::CONFIG, config("one", "two", &b));
	let start = || l.start("one", server::CONFIG, a.clone(), false);
	let pending = json!({"confirmed":1,"total":2,"pending":["two"]});
	{
		let one = start();
		assert!(allowed(&l, &one, "bob", ip));
		let alice = l.client("alice", "one", &a);
		let mut events = push::stream(&alice, "peers/events", 6);
		assert!(events.any(|v| v["series"]["one"].is_string()));
		let mut row = alice.get(HOST);
		row["host"]["clients"].as_object_mut().unwrap().remove("bob");
		assert!(alice.expect("PUT", HOST, &row, 200)["error"].is_null());
		assert!(events.any(|v| v["exclusions"]["one"] == pending));
	}
	// Two serves its stale list but cannot pull.
	let file = "two/server.toml";
	l.write(file, config("two", "one", "127.0.0.1:1"));
	let two = l.start("two", file, b, false);
	let one = start();
	let alice = l.client("alice", "one", &a);
	let mut events = push::stream(&alice, "peers/events", 24);
	let live = events
		.find(|v| v["series"]["one"].is_string() && v["series"]["two"].is_string())
		.unwrap();
	assert_eq!(live["exclusions"]["one"], pending);
	assert!(allowed(&l, &two, "bob", ip));
	assert!(!allowed(&l, &one, "bob", ip));
	l.replace(file, config("two", "one", &a));
	assert!(events.any(|v| v["exclusions"] == json!({})));
	for node in [&one, &two] {
		assert!(allowed(&l, node, "alice", ip));
		assert!(!allowed(&l, node, "bob", ip));
	}
}
