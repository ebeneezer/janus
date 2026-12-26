// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn leaf(n: &Node) -> String {
	String::from_utf8(output(&mut n.web("--web-certificate"))).unwrap()
}

fn persisted(l: &Lab, leaf: &str, ca: &str) -> toml_edit::DocumentMut {
	let cfg = l.text(FIRST).parse::<toml_edit::DocumentMut>().unwrap();
	let chain = cfg["https"]["chain"].as_str().unwrap();
	assert_eq!(
		chain.split_whitespace().collect::<String>(),
		format!("{leaf}{ca}").split_whitespace().collect::<String>()
	);
	assert!(cfg["tls_state"]["renew"].as_integer().unwrap() > time::OffsetDateTime::now_utc().unix_timestamp());
	assert_ne!(cfg["identity"]["ca.pem"].as_str().unwrap().trim(), ca.trim());
	cfg
}

pub(super) fn verify(l: &Lab, server: Node, mut a: Node, ca: &str, original: String) {
	let endpoint = server.addr.clone();
	let addr = a.addr.clone();
	let session = a.cookie.take();
	persisted(l, &original, ca);
	drop((a, server));
	let resumed = l.start("one", SETTINGS, endpoint, false);
	let mut n = l.start("", FIRST, addr.clone(), true);
	n.cookie = session;
	assert_eq!(n.hive_ca(), ca);
	assert_eq!(leaf(&n), original);
	assert_eq!(n.get(HOST)["host"]["name"], "one");
	drop(n);

	let mut cfg = persisted(l, &original, ca);
	cfg["tls_state"]["renew"] = toml_edit::value(1i64);
	l.write(FIRST, cfg.to_string());
	let n = l.start("", FIRST, addr, true);
	until(20, || leaf(&n) != original);
	assert_eq!(n.hive_ca(), ca);
	persisted(l, &leaf(&n), ca);
	download::verify(&n, ca);
	drop(resumed);
}
