// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn deleting_archives() {
	let l = Lab::catalog();
	for (name, size) in [("old", 2), ("mid", 3), ("last", 1)] {
		let dir = format!("src/{name}");
		l.mkdir(&format!("{dir}/nested"));
		indexer::timed(
			&l,
			&format!("{dir}/nested/file"),
			&vec![b'x'; size],
			2_000_000_000 + size as u64,
		);
		l.write("shared", "1234");
		l.borg(&["create", &format!("./repo::{name}"), "shared", &dir]);
	}
	let daemon = l.indexer();
	for (name, count, expected) in [
		("", 3, "4|7|10|2000000003000000000"),
		("mid", 2, "3|5|7|2000000002000000000"),
		("old", 1, "2|3|5|2000000001000000000"),
		("last", 0, "0|0|0|"),
	] {
		if !name.is_empty() {
			l.borg(&["delete", &format!("./repo::{name}")]);
		}
		l.published(&daemon, count);
		let fields = l.sql("SELECT files,folders,bytes,latest_ns FROM janus_browse.totals WHERE path=''");
		assert_eq!(fields, expected);
		if !name.is_empty() {
			assert_eq!(
				l.sql(&format!(
					"SELECT count(*) FROM janus_browse.totals WHERE path LIKE 'src/{name}%'"
				)),
				"0"
			);
		}
		let rows = if count == 0 { 1 } else { 2 * count + 2 };
		assert_eq!(l.sql("SELECT count(*) FROM janus_browse.totals"), rows.to_string());
	}
}
