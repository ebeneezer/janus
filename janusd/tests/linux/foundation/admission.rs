// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated Linux installer, TLS and curl"]
fn single_client_before_database() {
	let l = lab();
	let (server, ticket) = launch(&l);
	let a = client(&l, "a.toml");
	let b = client(&l, "b.toml");
	a.expect("POST", JOIN, &ticket, 204);
	assert_eq!(a.get("client/peers"), json!(["one"]));
	assert_eq!(a.get(HOST)["host"]["name"], "one");
	let cfg = l.text(SETTINGS);
	assert!(cfg.contains("hive_founded = true"));
	assert!(!cfg.contains("PRIVATE KEY"));
	assert!(!a.get(HOST).to_string().contains("web_ca"));
	assert_eq!(fs::metadata(l.p(SETTINGS)).unwrap().permissions().mode() & 0o777, 0o600);
	assert!(!l.text("a.toml").contains(ticket.as_str().unwrap()));
	b.expect("POST", JOIN, &ticket, 400);
	let addr = server.addr.clone();
	drop(server);
	let resumed = l.start("one", SETTINGS, addr, false);
	assert_eq!(a.get(HOST)["host"]["name"], "one");
	b.expect("POST", JOIN, &ticket, 400);
	assert!(l.text(SETTINGS) == cfg);
	drop(resumed);
}

#[test]
#[ignore = "isolated Linux installer, TLS and curl"]
fn restart_drops_unused_grant() {
	let l = lab();
	let (server, ticket) = launch(&l);
	let addr = server.addr.clone();
	drop(server);
	let resumed = l.start("one", SETTINGS, addr, false);
	let a = client(&l, "a.toml");
	a.expect("POST", JOIN, &ticket, 400);
	assert!(l.text(SETTINGS).contains("hive_founded = false"));
	drop(resumed);
}
