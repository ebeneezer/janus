// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod request;
use request::status;

#[test]
#[ignore = "isolated resolver, Linux namespaces and curl"]
fn before_enrollment() {
	if namespace::isolated("acme::aliases::before_enrollment") {
		return;
	}
	let l = Lab::new();
	let (n, _) = pki::start(&l);
	let alias = "alias.example.test";
	until(10, || hit(&n, l.p("one.pub").to_str().unwrap()));
	for (name, expected) in [
		(HOSTNAME, 200),
		(alias, 200),
		("remote.example.test", 421),
		("unknown.example.test", 421),
		("deep.nested.example.test", 0),
	] {
		assert_eq!(status(&n, name, name, None), expected, "{name}");
	}
	assert_eq!(status(&n, HOSTNAME, alias, None), 403);
	let port = n.addr.split_once(':').unwrap().1;
	let out = output(l.daemon("", "client.toml").args(["--web-bootstrap", "--first", port]));
	let page = String::from_utf8(out).unwrap();
	let prefix = format!("href=\"https://{HOSTNAME}:{port}/#first=");
	let token = page.split_once(&prefix).unwrap().1.split('"').next().unwrap();
	for (name, code) in [(alias, 401), (HOSTNAME, 204), (HOSTNAME, 401)] {
		assert_eq!(status(&n, name, name, Some(token)), code);
	}
}
