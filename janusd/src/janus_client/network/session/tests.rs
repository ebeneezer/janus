// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::Reach;
use super::*;
use axum::http::{HeaderMap, Method};
mod dns;
mod navigation;
mod pairing;
mod persistence;

#[test]
fn transport_is_checked_before_pairing() {
	let mut h = HeaderMap::new();
	h.insert("host", "100.88.88.1:8420".parse().unwrap());
	let mut link = Link {
		local: "100.88.88.1:8420".parse().unwrap(),
		peer: "100.88.88.2".parse().unwrap(),
		reach: Reach::Local,
	};
	assert!(link.scope(&h, &Method::GET, false, None).is_none());
	link.reach = Reach::Tail;
	assert!(link.scope(&h, &Method::GET, false, None).is_some());
	assert!(link.scope(&h, &Method::POST, false, None).is_none());
	link.peer = "192.168.1.5".parse().unwrap();
	assert!(link.scope(&h, &Method::GET, false, None).is_none());
	h.insert("host", "localhost:23456".parse().unwrap());
	link.peer = link.local.ip();
	assert!(link.scope(&h, &Method::GET, false, None).is_some());
	h.insert("sec-fetch-site", "cross-site".parse().unwrap());
	assert!(link.scope(&h, &Method::GET, false, None).is_none());
	h.remove("sec-fetch-site");
	h.insert("host", "untrusted.example:8420".parse().unwrap());
	assert!(link.scope(&h, &Method::GET, false, None).is_none());
}
