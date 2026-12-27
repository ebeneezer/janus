// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod aliases;
mod namespace;
mod pki;
mod settings;
const HOSTNAME: &str = "primary.example.test";

fn hit(n: &Node, key: &str) -> bool {
	let port = n.addr.split_once(':').unwrap().1;
	n.anonymous()
		.args([
			"-s",
			"--noproxy",
			"*",
			"--max-time",
			"3",
			"--resolve",
			&format!("{HOSTNAME}:{port}:127.0.0.1"),
			"--pinnedpubkey",
			key,
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			&format!("https://{HOSTNAME}:{port}/api/client"),
		])
		.output()
		.unwrap()
		.stdout
		== b"401"
}

#[test]
#[ignore = "two live certificate refresh intervals, curl"]
fn automatic_renewal() {
	if namespace::isolated("acme::automatic_renewal") {
		return;
	}
	let l = Lab::new();
	let (mut n, key) = pki::start(&l);
	let first = l.p("one.pub");
	let first = first.to_str().unwrap();
	until(12, || {
		assert!(n.child.try_wait().unwrap().is_none());
		hit(&n, first)
	});
	let res = n
		.anonymous()
		.args([
			"-s",
			"--max-time",
			"3",
			"--noproxy",
			"*",
			&format!("http://{}/", n.addr),
		])
		.output()
		.unwrap();
	assert!(!res.status.success() && res.stdout.is_empty());
	assert!(!l.text("client.toml").contains("PRIVATE KEY"));
	l.replace("fullchain.pem", l.text("next.pem"));
	pki::protect(&l);
	pause(62500);
	assert!(hit(&n, first));
	l.replace("privkey.pem", key);
	pki::protect(&l);
	let second = l.p("two.pub");
	until(70, || hit(&n, second.to_str().unwrap()));
	assert!(!hit(&n, first));
	assert!(n.child.try_wait().unwrap().is_none());
}
