// SPDX-License-Identifier: GPL-3.0-or-later
//! Two clients, each connected to a different member of a replicated Hive.
use super::*;
mod http;
use http::*;
#[test]
#[ignore = "two isolated Janus replicas, OpenSSL, Borg and curl"]
fn approval_across_servers() {
	let l = Lab::new();
	l.identities();
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let a = port();
	let b = port();
	for (name, peer, addr) in [("one", "two", &b), ("two", "one", &a)] {
		l.write(&format!("{name}/server.toml"),format!("name='{name}'\n[clients]\nalice='127.0.0.1'\nbob='127.0.0.1'\n[replicas]\n{peer}='{addr}'\n[database]\nbackend='sqlite'\ncatalog='{}/{name}.sqlite3'\n",l.base()));
	}
	let one = l.start("one", server::CONFIG, a, false);
	let two = l.start("two", "two/server.toml", b, false);
	let alice = l.client("alice", "one", &one.addr);
	let bob = l.client("bob", "two", &two.addr);
	assert_eq!(alice.hive_ca(), bob.hive_ca());
	until(10, || alice.get("client/peers/series")["one"].is_string());
	for allow in [false, true] {
		let jar = tempfile::NamedTempFile::new().unwrap();
		let (status, data) = call(&alice, &jar, "request", "");
		assert_eq!(status, 200);
		let token = data["token"].as_str().unwrap();
		assert_eq!(call(&alice, &jar, "request", "").0, 429);
		assert_eq!(call(&alice, &jar, "result", token).0, 202);
		let choice = prompt(&bob, &data, allow);
		assert_eq!(call(&alice, &jar, "decide", "{}").0, 401);
		bob.expect("POST", "client/browser/decide", &choice, 204);
		verify(&alice, &jar, token, allow);
	}
}
