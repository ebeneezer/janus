// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::http::{HeaderMap, Method};
mod dns;
mod navigation;
mod pairing;

#[test]
fn persistent_sessions_are_scoped() {
	let sessions = |key: &str| {
		let mut config = file::Client::default();
		config.identity.insert("key.pem".into(), key.into());
		Sessions::new(&config).unwrap()
	};
	let mut headers = HeaderMap::new();
	let cookie = sessions("client").cookie("local", 8420, 100);
	assert!(cookie.contains("HttpOnly; SameSite=Strict; Path=/api/"));
	let value = cookie.split_once(';').unwrap().0.parse().unwrap();
	headers.insert("cookie", value);
	let check = |key, scope, port, time| sessions(key).check(&headers, scope, port, time).is_some();
	assert!(check("client", "local", 8420, 200));
	assert!(!check("other", "local", 8420, 200));
	assert!(!check("client", "elsewhere", 8420, 200));
	assert!(!check("client", "local", 8422, 200));
	assert!(!check("client", "local", 8420, 100 + 30 * 86400));
}

#[test]
fn transport_is_checked_before_pairing() {
	let mut h = HeaderMap::new();
	h.insert("host", "100.88.88.1:8420".parse().unwrap());
	let mut link = Link {
		local: "100.88.88.1:8420".parse().unwrap(),
		peer: "100.88.88.2".parse().unwrap(),
		tailnet: false,
	};
	assert!(link.scope(&h, &Method::GET, false).is_none());
	link.tailnet = true;
	assert!(link.scope(&h, &Method::GET, false).is_some());
	assert!(link.scope(&h, &Method::POST, false).is_none());
	link.peer = "192.168.1.5".parse().unwrap();
	assert!(link.scope(&h, &Method::GET, false).is_none());
	h.insert("host", "localhost:23456".parse().unwrap());
	link.peer = link.local.ip();
	assert!(link.scope(&h, &Method::GET, false).is_some());
	h.insert("sec-fetch-site", "cross-site".parse().unwrap());
	assert!(link.scope(&h, &Method::GET, false).is_none());
	h.remove("sec-fetch-site");
	h.insert("host", "untrusted.example:8420".parse().unwrap());
	assert!(link.scope(&h, &Method::GET, false).is_none());
}
