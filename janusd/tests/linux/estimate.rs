// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "client loopback"]
fn size_counts_overlaps_once() {
	let l = Lab::new();
	l.write("empty.toml", "[servers]\n");
	l.mkdir("source");
	l.write("source/one", "abc");
	l.write("source/two", "de");
	symlink("/etc/passwd", l.p("source/link")).unwrap();
	let a = l.start("alice", "empty.toml", port(), true);
	let url = "client/backup-size";
	assert_eq!(
		a.post(url, &json!([l.p("source"), l.p("source/one"), l.p("source")])),
		"5"
	);
	a.expect("POST", url, &json!(["/etc"]), 422);
	a.expect("POST", url, &json!([l.p("source/../source")]), 400);
}
