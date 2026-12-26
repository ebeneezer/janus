// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn only_configured_https_origin_accepted() {
	let link = Link {
		local: "100.88.88.1:8420".parse().unwrap(),
		peer: "100.88.88.2".parse().unwrap(),
		reach: crate::janus_client::network::Reach::Tail,
	};
	let dns = Some("client.example.org");
	let mut h = HeaderMap::new();
	for (host, ok) in [
		("client.example.org:8420", true),
		("client.example.org:8421", false),
		("other.example.org:8420", false),
		("user@client.example.org:8420", false),
		("client.example.org", false),
	] {
		h.insert("host", host.parse().unwrap());
		assert_eq!(link.scope(&h, &Method::GET, false, dns).is_some(), ok);
	}
	h.insert("host", "client.example.org:8420".parse().unwrap());
	for (origin, ok) in [
		("http://client.example.org:8420", false),
		("https://client.example.org:8420", true),
		("https://client.example.org", false),
	] {
		h.insert("origin", origin.parse().unwrap());
		assert_eq!(link.scope(&h, &Method::POST, false, dns).is_some(), ok);
	}
	h.append("host", "client.example.org:8420".parse().unwrap());
	assert!(link.scope(&h, &Method::GET, true, dns).is_none());
}
