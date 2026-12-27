// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn paired(l: &Lab, n: &Node, token: &str) {
	assert!(!l.text(FIRST).contains(token));
	let out = cli::command(l, n, BOOT).output().unwrap();
	assert!(!out.status.success() && out.stdout.is_empty());
	assert_eq!(n.get("client/peers"), json!(["one"]));
}

pub(super) fn verify(l: &Lab, n: &mut Node, token: &str) {
	paired(l, n, token);
	// Avoid Lab::start, which automatically authenticates a new browser.
	n.child.kill().unwrap();
	n.child.wait().unwrap();
	n.child = l
		.daemon("", FIRST)
		.args(["--bind", &n.addr, "--client"])
		.spawn()
		.unwrap();
	n.hive_ca();
	paired(l, n, token);
	let origin = format!("https://{}", n.addr);
	exchange(n, "first", &origin, token, 401);
	n.cookie = None;
	n.bytes("GET", "api/client", None, 401);
}
