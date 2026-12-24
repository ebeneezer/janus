// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "requires PostgreSQL, OpenSSL and curl"]
fn new_replica_reaches_both_clients() {
	let l = Lab::database();
	let (one, two) = l.hive(false);
	let a = l.client("alice", "one", &one.addr);
	let b = l.client("bob", "one", &one.addr);
	let peers = "client/peers";
	let revision = |n: &Node| n.get("client/peers/changes?after=0");
	let versions = [revision(&a), revision(&b)];
	pause(600);
	for n in [&a, &b] {
		assert_eq!(n.get(peers), json!(["one"]));
	}
	let start = Instant::now();
	l.replace(
		server::CONFIG,
		format!("{}[replicas]\ntwo=\"{}\"\n", l.config(), two.addr),
	);
	until(5, || [&a, &b].iter().all(|n| n.get(peers) == json!(["one", "two"])));
	for (n, old) in [&a, &b].into_iter().zip(versions) {
		assert_ne!(revision(n), old);
		assert_eq!(n.get(&format!("{peers}/changes?after={old}")), revision(n));
		assert_eq!(n.get(HOST)["host"]["name"], "one");
		assert_eq!(n.get("client/hosts/two")["host"]["name"], "two");
	}
	for name in ["alice", "bob"] {
		let cfg: toml::Value = toml::from_str(&l.text(&format!("{name}-one.toml"))).unwrap();
		assert_eq!(cfg["servers"]["one"].as_str(), Some(one.addr.as_str()));
		assert_eq!(cfg["servers"]["two"].as_str(), Some(two.addr.as_str()));
	}
	println!("Both clients discovered the replica in {:?}", start.elapsed());
}
