// SPDX-License-Identifier: GPL-3.0-or-later
//! Real clock, one open EventSource, no client polling.
use super::*;
use std::io::{BufRead, BufReader};
/// Read authenticated JSON events until the connection closes or the deadline expires.
pub(super) fn stream(n: &Node, path: &str, seconds: u8) -> impl Iterator<Item = V> {
	let mut c = n
		.curl()
		.args([
			"-Ns",
			"--noproxy",
			"*",
			"-m",
			&seconds.to_string(),
			&format!("https://{}/api/client/{path}", n.addr),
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
	let mut events = stream(&a, "peers/events", 100);
	let version = |v: &V| v["series"]["one"] == "1";
	assert!(events.any(|v| version(&v)));
	let addr = one.addr.clone();
	let mut metrics = stream(&a, "metrics/one", 100);
	assert!(metrics.next().unwrap()["ping_ms"].is_number());
	let now = Instant::now();
	drop(one);
	assert_eq!(events.next().unwrap()["series"]["one"], V::Null);
	assert!((55..=63).contains(&now.elapsed().as_secs()));
	let back = l.start("one", server::CONFIG, addr, false);
	assert!(version(&events.next().unwrap()));
	drop(back);
}
