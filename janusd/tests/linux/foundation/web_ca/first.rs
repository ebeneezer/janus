// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod cli;
mod persist;
mod post;
use post::exchange;
const BOOT: &str = "--web-bootstrap";

#[test]
#[ignore = "new client, private installer pipe and HTTPS"]
fn enroll_and_open() {
	let l = lab();
	let (server, key) = launch(&l);
	let mut n = l.unpaired(FIRST);
	let token = cli::issue(&l, &n, Some(key.as_str().unwrap()));
	verify(&l, &mut n, &token);
	drop(server);
}

#[test]
#[ignore = "enrolled client, private installer pipe and HTTPS"]
fn existing_client() {
	let l = lab();
	let (server, key) = launch(&l);
	let mut n = l.unpaired(FIRST);
	enroll(&n, &key, true);
	n.hive_ca();
	n.authorize(l.daemon("", FIRST));
	n.cookie = None;
	let old = cli::issue(&l, &n, None);
	let token = cli::issue(&l, &n, None);
	let origin = format!("https://{}", n.addr);
	exchange(&mut n, "first", &origin, &old, 401);
	let recovery = String::from_utf8(output(&mut n.web("--recover-browser"))).unwrap();
	let code = recovery.trim().strip_prefix(&format!("{origin}/#recover=")).unwrap();
	exchange(&mut n, "first", &origin, code, 401);
	exchange(&mut n, "session", &origin, &token, 401);
	verify(&l, &mut n, &token);
	drop(server);
}

fn verify(l: &Lab, n: &mut Node, token: &str) {
	let html = String::from_utf8(output(&mut n.web(BOOT))).unwrap();
	assert!(!html.contains("#first=") && !html.contains(token));
	let origin = format!("https://{}", n.addr);
	for other in ["", "https://wrong.example"] {
		exchange(n, "first", other, token, 403);
	}
	exchange(n, "first", &origin, "bad", 401);
	n.bytes("GET", "api/client", None, 401);
	exchange(n, "first", &origin, token, 204);
	exchange(n, "first", &origin, token, 401);
	persist::verify(l, n, token);
}
