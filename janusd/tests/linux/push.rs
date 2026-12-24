// SPDX-License-Identifier: GPL-3.0-or-later
//! Real clock, one open EventSource, no client polling.
use super::*;
use std::io::{BufRead, BufReader};
fn stream(n: &Node, path: &str) -> impl Iterator<Item = V> {
	let mut c = Command::new("curl")
		.args([
			"-q",
			"-Ns",
			"--noproxy",
			"*",
			"-m",
			"100",
			&format!("http://{}/api/client/{path}", n.addr),
		])
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	let out = c.stdout.take().unwrap();
	std::thread::spawn(move || c.wait().unwrap());
	BufReader::new(out)
		.lines()
		.map_while(Result::ok)
		.filter_map(|s| serde_json::from_str(s.strip_prefix("data:")?).ok())
}
#[test]
#[ignore = "one-minute silence and recovery with actual mTLS clients"]
fn passive_expiry() {
	let l = Lab::database();
	l.write(server::CONFIG, l.local());
	let (one, a) = l.pair();
	let mut events = stream(&a, "peers/events");
	let version = |v: &V| v["series"]["one"] == "1";
	assert!(events.any(|v| version(&v)));
	let addr = one.addr.clone();
	let mut metrics = stream(&a, "metrics/one");
	assert!(metrics.next().unwrap()["ping_ms"].is_number());
	let now = Instant::now();
	drop(one);
	assert_eq!(events.next().unwrap()["series"]["one"], V::Null);
	assert!((55..=63).contains(&now.elapsed().as_secs()));
	let back = l.start("one", server::CONFIG, addr, false);
	assert!(version(&events.next().unwrap()));
	drop(back);
}
