// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated Linux installer, TLS and curl"]
fn last_client_removed() {
	let l = lab();
	let (server, ticket) = launch(&l);
	let original = l.text(SETTINGS);
	let a = client(&l, "a.toml");
	a.expect("POST", JOIN, &ticket, 204);
	l.replace(SETTINGS, original.replace("= false", "= true"));
	until(8, || l.text(SETTINGS).contains("revoked"));
	let b = client(&l, "b.toml");
	b.expect("POST", JOIN, &ticket, 400);
	let addr = server.addr.clone();
	drop(server);
	let resumed = l.start("one", SETTINGS, addr, false);
	a.bytes("GET", "api/client/hosts/one", None, 502);
	b.expect("POST", JOIN, &ticket, 400);
	assert!(l.text(SETTINGS).contains("hive_founded = true"));
	drop(resumed);
}

#[test]
#[ignore = "isolated Linux installer, TLS and curl"]
fn grant_cannot_follow_reloaded_settings() {
	let l = lab();
	let (mut server, ticket) = launch(&l);
	let raw = l.text(SETTINGS);
	let (tx, rx) = std::sync::mpsc::channel();
	let log = BufReader::new(server.child.stderr.take().unwrap());
	std::thread::spawn(move || {
		for line in log.lines().map_while(Result::ok) {
			if line.contains("configuration applied") && tx.send(()).is_err() {
				break;
			}
		}
	});
	for cfg in [format!("loglevel=4\n{raw}"), raw] {
		l.replace(SETTINGS, cfg);
		rx.recv_timeout(Duration::from_secs(8)).unwrap();
	}
	client(&l, "a.toml").expect("POST", JOIN, &ticket, 400);
	assert!(l.text(SETTINGS).contains("hive_founded = false"));
}
