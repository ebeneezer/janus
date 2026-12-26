// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "real command, loopback client and disposable credentials"]
fn browser_survives_restart_but_not_replacement() {
	let l = Lab::new();
	l.identities();
	let addr = port();
	let start = |name: &str| {
		let cfg = "browser.toml";
		let key = l.text(&format!("{name}/key.pem"));
		l.write(cfg, format!("[identity]\n'key.pem'='''{key}'''\n"));
		l.start(name, cfg, addr.clone(), true)
	};
	let mut first = start("alice");
	assert_eq!(first.get("client")["profile"], "client");
	let saved = first.cookie.take();
	drop(first);
	let mut restarted = start("alice");
	restarted.cookie = saved;
	assert_eq!(restarted.get("client")["profile"], "client");
	let saved = restarted.cookie.take();
	drop(restarted);
	let mut other = start("bob");
	other.cookie = saved;
	other.bytes("GET", "api/client", None, 401);
}
