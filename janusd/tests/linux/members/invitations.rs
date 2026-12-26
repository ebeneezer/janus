// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
#[ignore = "two loopback replicas, SQLite, OpenSSL, curl and kill"]
fn removal_cancels_both_invitations() {
	let l = Lab::new();
	l.identities();
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let a = port();
	let b = port();
	let ip = "127.0.0.1";
	let server = |name: &str, addr: String, peer: &str, other: &str| {
		let file = format!("{name}/server.toml");
		l.write(&file, format!("name='{name}'\nbind='{addr}'\n[clients]\nalice='{ip}'\nbob='{ip}'\n[replicas]\n{peer}='{other}'\n[database]\nbackend='sqlite'\ncatalog='{}/{name}.sqlite3'\n",l.base()));
		l.start(name, &file, addr, false)
	};
	let one = server("one", a.clone(), "two", &b);
	let two = server("two", b, "one", &a);
	let alice = l.client("alice", "one", &one.addr);
	let bob = l.client("bob", "two", &two.addr);
	let invite = || alice.post("client/invite", &json!("one"));
	let local = invite();
	let remote = bob.post("client/invite", &json!("two"));
	// Pause replication without losing the outstanding invitation on restart.
	let signal = |s: &str| output(l.cmd("kill").arg(s).arg(two.child.id().to_string()));
	signal("-STOP");
	let mut row = alice.get(HOST);
	row["host"]["clients"].as_object_mut().unwrap().remove("bob");
	assert!(alice.expect("PUT", HOST, &row, 200)["error"].is_null());
	signal("-CONT");
	for node in [&one, &two] {
		until(25, || !allowed(&l, node, "bob", ip) && allowed(&l, node, "alice", ip));
	}
	let guest = l.start("", "guest.toml", port(), true);
	for key in [local, remote] {
		guest.expect("POST", "client/join", &key, 400);
		assert_eq!(guest.get("client/peers"), json!([]));
	}
	guest.expect("POST", "client/join", &invite(), 204);
	assert_eq!(guest.get("client/peers")[0], "one");
}
