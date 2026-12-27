// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn only_one_related_and_matching_certificate() {
	let live = tempfile::tempdir().unwrap();
	let host = "node.example.test";
	let select = || lineage(live.path(), host.into());
	let put = |label: &str, pattern: &str| {
		let folder = live.path().join(label);
		fs::create_dir_all(&folder).unwrap();
		let cert = rcgen::generate_simple_self_signed(vec![pattern.to_string()]).unwrap();
		fs::write(folder.join("fullchain.pem"), cert.cert.pem()).unwrap();
	};
	let wildcard = "*.example.test";
	put("unrelated.test", wildcard);
	put("example.test-old", wildcard);
	put("example.test", "*.nested.example.test");
	assert!(select().is_none());
	put("example.test-0001", wildcard);
	let choice = select().unwrap();
	assert!(choice.fullchain.ends_with("example.test-0001/fullchain.pem"));
	assert!(choice.read().is_err());
	put("node.example.test-0002", host);
	assert!(select().is_none());
	put(host, host);
	assert!(select().unwrap().privkey.ends_with("node.example.test/privkey.pem"));
}
