// SPDX-License-Identifier: GPL-3.0-or-later
//! A new Hive bootstraps two different clients without an existing browser.
use super::*;
mod download;
mod first;
mod isolation;
mod renewal;
mod upgrade;
const FIRST: &str = "first.toml";
const CA: &str = "api/client/https/ca";

fn enroll(n: &Node, ticket: &V, accept: bool) {
	let mut cli = n
		.web("--enroll-client")
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.unwrap();
	let key = ticket.as_str().unwrap();
	writeln!(cli.stdin.take().unwrap(), "{key}").unwrap();
	let out = cli.wait_with_output().unwrap();
	assert!(!String::from_utf8_lossy(&out.stderr).contains(key));
	assert_eq!(out.status.success(), accept);
	assert!(!String::from_utf8_lossy(&out.stdout).contains(key));
	if accept {
		assert!(out.stdout == b"Enrolled\n");
	}
}

#[test]
#[ignore = "isolated installation, two loopback clients and curl"]
fn shared_root() {
	let l = lab();
	let (server, ticket) = launch(&l);
	let mut a = client(&l, FIRST);
	a.bytes("GET", CA, None, 404);
	for action in ["--web-ca", "--web-bootstrap"] {
		let out = a.web(action).output().unwrap();
		let text = String::from_utf8(out.stdout).unwrap();
		assert!(!out.status.success() && !text.contains("-----BEGIN") && !text.contains("<html"));
	}
	enroll(&a, &ticket, true);
	let root = a.hive_ca();
	a.bytes("GET", CA, None, 401);
	a.cookie = None;
	a.authorize(l.daemon("", FIRST));
	download::verify(&a, &root);
	let addr = server.addr.clone();
	drop(server);
	l.write(
		SETTINGS,
		format!(
			"{}\n[database]\nbackend='sqlite'\ncatalog='{}/test.sqlite3'\n",
			l.text(SETTINGS),
			l.base()
		),
	);
	let server = l.start("one", SETTINGS, addr, false);
	let b = l.unpaired("second.toml");
	enroll(&b, &ticket, false);
	enroll(&b, &a.post("client/invite", &json!("one")), true);
	assert_eq!(root, b.hive_ca());
	let leaf = renewal::leaf(&a);
	assert_ne!(leaf, renewal::leaf(&b));
	renewal::verify(&l, server, a, &root, leaf);
}
