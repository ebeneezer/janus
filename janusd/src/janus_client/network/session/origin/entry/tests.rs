// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
fn only_dns_names_on_the_selected_port() {
	let mut link = Link {
		local: "100.88.88.1:8420".parse().unwrap(),
		peer: "100.88.88.2".parse().unwrap(),
		tailnet: true,
	};
	let mut h = HeaderMap::new();
	for host in [
		"other.example:9400",
		"host",
		"100.88.88.12:8420",
		"a@host.example:8420",
		"user.example:1:8420",
		"a.test/path:8420",
	] {
		h.insert("host", host.parse().unwrap());
		assert!(link.alias(&h).is_none());
	}
	h.insert("host", "client.example.org:8420".parse().unwrap());
	assert_eq!(link.alias(&h), Some("client.example.org"));
	link.tailnet = false;
	assert!(link.alias(&h).is_none());
	link.tailnet = true;
	link.peer = "192.168.50.3".parse().unwrap();
	assert!(link.alias(&h).is_none());
	link.peer = "100.88.88.2".parse().unwrap();
	h.append("host", "client.example.org:8420".parse().unwrap());
	assert!(link.alias(&h).is_none());
}
