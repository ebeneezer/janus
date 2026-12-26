// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
const HOME: &str = "127.0.0.1";

#[test]
#[ignore = "isolated replicas without a database"]
fn stale_peer_can_add_only_new_devices() {
	let l = Lab::new();
	l.identities();
	let b = port();
	let base = format!("name='one'\n[replicas]\ntwo='{b}'\n");
	l.write(server::CONFIG, format!("{base}[clients]\nbob='{HOME}'\n"));
	let s = l.start("one", server::CONFIG, port(), false);
	assert!(allowed(&l, &s, "bob", HOME));
	l.replace(server::CONFIG, base);
	until(7, || l.config().contains("revoked") && !allowed(&l, &s, "bob", HOME));
	drop(s);
	// One-way replication intentionally leaves the source unaware of Bob's revocation.
	let cfg = "two/server.toml";
	l.write(
		cfg,
		format!("name='two'\n[clients]\nalice='{HOME}'\nbob='{HOME}'\n[replicas]\none='{HOME}:1'\n"),
	);
	let source = l.start("two", cfg, b, false);
	assert!(allowed(&l, &source, "bob", HOME));
	let server = l.start("one", server::CONFIG, port(), false);
	until(25, || allowed(&l, &server, "alice", HOME));
	assert!(!allowed(&l, &server, "bob", HOME));
	assert!(!allowed(&l, &server, "bob", "127.0.0.2"));
}
