// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn legacy_hive_prefers_founder_and_preserves_claims() {
	let a = Server::parse("name='one'\n[replicas]\ntwo='127.0.0.1:2'").unwrap();
	let mut b = Server::parse("name='two'\n[replicas]\none='127.0.0.1:1'").unwrap();
	assert!(selected(&a, &[vote(&b)]));
	assert!(!selected(&b, &[vote(&a)]));
	b.hive_founded = Some(true);
	assert!(!selected(&a, &[vote(&b)]));
	assert!(selected(&b, &[vote(&a)]));
	b.web_ca = Some(WebCa::Replica { pin: "saved".into() });
	b.replicas.clear();
	assert!(!selected(&b, &[]));
	b.hive_founded = None;
	assert!(!selected(&a, &[vote(&b)]));
}
