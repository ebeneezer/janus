// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod attach;
mod https;
mod import;
mod recovery;
mod scan;
use https::{closed, page};

fn install(l: &Lab) -> (Node, V) {
	let pair = launch(l);
	let bundle: V = serde_json::from_str(&l.text(BUNDLE)).unwrap();
	l.write("root.pem", bundle["ca.pem"].as_str().unwrap());
	pair
}

#[test]
#[ignore = "isolated installer, HTTPS and curl"]
fn installer_and_concurrent_browsers_share_one_ticket() {
	let l = lab();
	let (server, key) = install(&l);
	let svg = std::thread::scope(|s| {
		let first = s.spawn(|| page(&l, &server));
		let second = page(&l, &server);
		assert!(first.join().unwrap() == second);
		second
	});
	https::matches_ticket(&svg, key.as_str().unwrap());
	https::restricted(&l, &server);
	let a = client(&l, "a.toml");
	a.expect("POST", JOIN, &key, 204);
	closed(&l, &server);
	assert_eq!(a.get(HOST)["host"]["name"], "one");
	drop(a);
	closed(&l, &server);
}

#[test]
#[ignore = "isolated installer, HTTPS and curl"]
fn restart_replaces_unredeemed_qr() {
	let l = lab();
	let (server, key) = install(&l);
	let original = page(&l, &server);
	let addr = server.addr.clone();
	drop(server);
	let server = l.start("one", SETTINGS, addr, false);
	let fresh = page(&l, &server);
	assert!(fresh != original);
	client(&l, "a.toml").expect("POST", JOIN, &key, 400);
	assert!(fresh == page(&l, &server));
}

#[test]
#[ignore = "isolated legacy server, OpenSSL and curl"]
fn offline_replica_blocks_qr() {
	let l = lab();
	l.identities();
	l.write("root.pem", l.text("ca.pem"));
	let addr = port();
	let cfg = format!("name='one'\nbind='{addr}'\n");
	l.write(SETTINGS, format!("{cfg}[replicas]\ntwo='127.0.0.1:1'\n"));
	let server = l.start("one", SETTINGS, addr, false);
	closed(&l, &server);
	l.replace(SETTINGS, cfg);
	until(8, || {
		https::request(&l, &server, "GET", "/")
			.stdout
			.starts_with(b"HTTP/1.1 200 ")
	});
	page(&l, &server);
}
