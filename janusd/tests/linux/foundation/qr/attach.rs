// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod existing;
mod interrupted;
mod persistence;
mod receipt;
mod rejection;
use existing::{ALICE, BOB, established};
const PEERS: &str = "client/peers";
const HOME: &str = "client/hosts/home";

fn both(n: &Node) {
	assert_eq!(n.get(PEERS), json!(["home", "one"]));
	assert_eq!(n.get(HOME)["host"]["name"], "home");
	assert_eq!(n.get(HOST)["host"]["name"], "one");
}

#[test]
#[ignore = "isolated HTTPS servers and two enrolled clients, no database"]
fn discovery_and_restart() {
	let l = lab();
	let (home, a, b) = established(&l);
	let other = lab();
	let (one, _) = install(&other);
	let (w, img) = scan::render(&page(&other, &one));
	let add = || scan::post(&a, "servers", &img, w, true, None);
	let before = [ALICE, BOB].map(|file| existing::identity(&l, file));
	assert_eq!(add(), 204);
	closed(&other, &one);
	until(30, || [&a, &b].iter().all(|n| n.get(PEERS) == json!(["home", "one"])));
	both(&a);
	both(&b);
	assert_eq!(add(), 409);
	persistence::verify(&l, &other, &home, &one);
	let servers = [persistence::server(&l, home), persistence::server(&other, one)];
	for (file, n) in [(ALICE, a), (BOB, b)] {
		both(&persistence::client(&l, file, n));
	}
	assert!([ALICE, BOB].map(|file| existing::identity(&l, file)) == before);
	drop(servers);
}
