// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "requires curl"]
fn levels_rejection_and_rebind() {
	let l = Lab::new();
	let a = port();
	let b = port();
	let busy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
	let cfg = "lab.toml";
	let write = |addr: &str, level, seconds| {
		l.replace(
			cfg,
			format!(
				r#"name="test"
bind="{addr}"
loglevel={level}
[indexer]
interval_seconds={seconds}"#
			),
		)
	};
	write(&a, 3, 60);
	let child = l
		.daemon("", cfg)
		.env("JOURNAL_STREAM", "1:1")
		.stdout(fs::File::create(l.p("log")).unwrap())
		.spawn()
		.unwrap();
	let mut n = Node {
		addr: a.clone(),
		child,
		cookie: None,
		ca: None,
	};
	let wait = |n: &Node, level, secs| {
		until(6, || {
			std::net::TcpStream::connect(&n.addr).is_ok() && n.get("server")["loglevel"] == level
		});
		assert_eq!(n.get("server")["indexer"]["interval_seconds"], secs);
	};
	wait(&n, 3, 60);
	for level in [1, 2, 4] {
		write(&a, level, 30);
		wait(&n, level, 30);
	}
	for (addr, level) in [(&a, 5), (&busy.local_addr().unwrap().to_string(), 3)] {
		write(addr, level, 60);
		pause(1600);
		wait(&n, 4, 30);
	}
	fs::remove_file(l.p(cfg)).unwrap();
	pause(1600);
	wait(&n, 4, 30);
	write(&b, 3, 61);
	n.addr = b;
	wait(&n, 3, 61);
	assert!(n.child.try_wait().unwrap().is_none());
	drop(n);
	let logs = l.text("log");
	assert_eq!(logs.matches("configuration rejected").count(), 3);
	assert!(logs.contains("<3>") && logs.contains("<6>"));
}
