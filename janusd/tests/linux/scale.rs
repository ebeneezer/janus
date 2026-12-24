// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL, 15000 files and Borg 1.4"]
fn mixed_blocks() {
	let l = Lab::catalog();
	l.mkdir("data");
	for i in 0..15000 {
		l.write(&format!("data/{i:05}"), "1");
	}
	l.borg(&["create", "./repo::first", "data"]);
	let n = l.indexer();
	let total = || l.sql("SELECT files,bytes FROM janus_browse.totals WHERE path=''");
	println!("initial {}", l.published(&n, 1)["last_change"]);
	assert_eq!(total(), "15000|15000");
	let unchanged = n.wait(|r| r["result"]["changed"] == false);
	println!("unchanged {}", unchanged["result"]);
	l.write("data/00000", "abc");
	fs::remove_file(l.p("data/10000")).unwrap();
	l.write("data/new", "0");
	l.borg(&["create", "./repo::second", "data"]);
	let mut peak = Duration::ZERO;
	let mut reads = 0;
	until(45, || {
		let start = Instant::now();
		let value = total();
		reads += 1;
		peak = peak.max(start.elapsed());
		if value == "15001|15003" {
			return true;
		}
		assert_eq!(value, "15000|15000");
		false
	});
	let change = &l.published(&n, 2)["last_change"];
	println!("update {change}, {reads} reads, slowest {peak:?}");
	assert!((1..15000).contains(&change["decoded"].as_u64().unwrap()));
	l.sql("ANALYZE catalog.member; ANALYZE catalog.file_version; ANALYZE janus_browse.tip");
	assert_eq!(
		l.sql("SELECT count(*) FROM janus_browse.node WHERE generations=2"),
		"15000"
	);
	assert_eq!(l.sql("SELECT count(*) FROM janus_browse.latest"), "15002");
}
