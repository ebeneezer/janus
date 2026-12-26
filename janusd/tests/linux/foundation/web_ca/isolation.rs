// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn create(l: &Lab) -> (Node, Node, String) {
	let (server, key) = launch(l);
	let client = l.unpaired(FIRST);
	enroll(&client, &key, true);
	assert!(output(&mut client.web("--web-bootstrap")).starts_with(b"<!doctype html>"));
	let root = client.hive_ca();
	(server, client, root)
}

#[test]
#[ignore = "independent loopback Hives with identical server names and IP addresses"]
fn separate_authorities() {
	let left = lab();
	let right = lab();
	let (one, a, first) = create(&left);
	let (two, b, second) = create(&right);
	assert_ne!(first, second);
	for (n, peer) in [(&a, &b), (&b, &a)] {
		let probe = |addr: &str| {
			n.anonymous()
				.args(["-s", "--noproxy", "*", "-m", "5", &format!("https://{addr}/")])
				.output()
				.unwrap()
		};
		assert!(probe(&n.addr).status.success());
		let mismatch = probe(&peer.addr);
		assert_eq!(mismatch.status.code(), Some(60));
		assert!(mismatch.stdout.is_empty());
	}
	drop((one, two));
}
