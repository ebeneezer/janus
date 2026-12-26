// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn complete_list_required_from_each_peer() {
	let mut c = Server::default();
	c.revoked.insert("old".into());
	assert!(Checks::new(&c).report().is_none());
	c.replicas.insert("two".into(), "127.0.0.1:2".parse().unwrap());
	c.replicas.insert("three".into(), "127.0.0.1:3".parse().unwrap());
	let mut checks = Checks::new(&c);
	assert!(!checks.observe("other", &c.revoked));
	assert!(checks.observe("two", &c.revoked));
	assert_eq!(checks.report().unwrap().pending, ["three"]);
	let previous = c.revoked.clone();
	c.revoked.insert("new".into());
	checks = Checks::new(&c);
	assert!(!checks.observe("two", &previous));
	assert_eq!(checks.report().unwrap().confirmed, 1);
	for peer in ["two", "three"] {
		assert!(checks.observe(peer, &c.revoked));
		assert!(!checks.observe(peer, &c.revoked));
	}
	assert!(checks.report().is_none());
	assert!(checks.observe("two", &previous));
	assert_eq!(checks.report().unwrap().pending, ["two"]);
}

#[test]
fn bounded_names_preserve_full_count() {
	let mut c = Server::default();
	for i in 1..100 {
		c.replicas.insert(format!("{i:0128}"), "127.0.0.1:2".parse().unwrap());
	}
	assert!(Checks::new(&c).report().is_none());
	c.revoked.insert("private".into());
	let report = Checks::new(&c).report().unwrap();
	assert_eq!((report.confirmed, report.total), (1, 100));
	let data = serde_json::to_string(&report).unwrap();
	assert!(data.len() < 1300 && !data.contains("private"));
}
