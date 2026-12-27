// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Check disk records before any restart can trigger fresh discovery.
pub(super) fn verify(l: &Lab, other: &Lab, home: &Node, one: &Node) {
	let read = |l: &Lab, file: &str| toml::from_str::<toml::Table>(&l.text(file)).unwrap();
	for (lab, peer, addr) in [(l, "one", &one.addr), (other, "home", &home.addr)] {
		let cfg = read(lab, SETTINGS);
		assert_eq!(cfg["replicas"].as_table().unwrap().len(), 1);
		assert_eq!(cfg["replicas"][peer].as_str(), Some(addr.as_str()));
		assert_eq!(cfg["clients"].as_table().unwrap().len(), 2);
	}
	for file in [ALICE, BOB] {
		let cfg = read(l, file);
		assert_eq!(cfg["servers"]["home"].as_str(), Some(home.addr.as_str()));
		assert_eq!(cfg["servers"]["one"].as_str(), Some(one.addr.as_str()));
		assert_ne!(cfg["identity"]["ca:one"], cfg["identity"]["ca.pem"]);
	}
}

/// Restart the same server with its saved identity.
pub(super) fn server(l: &Lab, n: Node) -> Node {
	let addr = n.addr.clone();
	drop(n);
	l.start("one", SETTINGS, addr, false)
}

/// Preserve the original browser grant and trust anchor.
pub(super) fn client(l: &Lab, file: &str, mut n: Node) -> Node {
	let browser = n.cookie.take();
	let addr = n.addr.clone();
	let ca = n.hive_ca();
	drop(n);
	let mut fresh = l.spawn("", file, addr, true);
	assert!(fresh.hive_ca() == ca);
	fresh.cookie = browser;
	fresh
}
