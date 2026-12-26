// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod confirm;
mod invitations;
mod reload;
mod revoke;
mod session;
mod stale;
fn get(l: &Lab, server: &Node, name: &str, source: &str, path: &str) -> Command {
	let mut c = l.cmd("curl");
	c.args([
		"-q",
		"-sf",
		"--noproxy",
		"*",
		"--max-time",
		"3",
		"--cacert",
		"ca.pem",
		"--interface",
		source,
	]);
	if !name.is_empty() {
		c.args([
			"--cert",
			&format!("{name}/cert.pem"),
			"--key",
			&format!("{name}/key.pem"),
		]);
	}
	c.arg(format!("https://{}/api/{path}", server.addr));
	c
}
fn allowed(l: &Lab, s: &Node, who: &str, ip: &str) -> bool {
	get(l, s, who, ip, "health").output().unwrap().status.success()
}

#[test]
#[ignore = "disposable loopback TLS identities and curl"]
fn roaming_and_strict_replicas() {
	let l = Lab::new();
	l.identities();
	l.write(
		server::CONFIG,
		"name='one'\n[clients]\nalice='127.0.0.1'\n[replicas]\ntwo='127.0.0.1:1'\n",
	);
	let s = l.start("one", server::CONFIG, port(), false);
	let home = "127.0.0.1";
	let away = "127.0.0.2";
	assert!(allowed(&l, &s, "alice", home));
	assert!(allowed(&l, &s, "two", home));
	let path = "hive/members";
	assert!(decode(&output(&mut get(&l, &s, "two", home, path))).is_array());
	assert!(!get(&l, &s, "alice", home, path).output().unwrap().status.success());
	for name in ["", "bob"] {
		assert!(!allowed(&l, &s, name, home));
	}
	assert!(!allowed(&l, &s, "two", away));
	assert!(allowed(&l, &s, "alice", away));
	let slow = std::net::TcpStream::connect(&s.addr).unwrap();
	assert!(allowed(&l, &s, "alice", away));
	drop(slow);
	assert!(allowed(&l, &s, "alice", away));
}
