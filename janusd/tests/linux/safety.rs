// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn resume(l: &Lab, n: Node) {
	l.sql("REVOKE INSERT ON janus_browse.published FROM CURRENT_USER");
	assert_eq!(
		l.sql("SELECT has_table_privilege('janus_browse.published','INSERT')"),
		"f"
	);
	l.borg(&["rename", "./repo::a", "renamed"]);
	n.wait(|row| row["result"]["sqlstate"] == "42501" && row["result"]["reason"] == "database");
	let count = || l.sql("SELECT count(*) FROM catalog.archive");
	let name = || l.sql("SELECT convert_from(archive_name,'UTF8') FROM janus_browse.published");
	assert_eq!(count(), "4");
	assert_eq!(name(), "a");
	drop(n);
	l.sql("GRANT INSERT ON janus_browse.published TO CURRENT_USER");
	let n = l.indexer();
	n.wait(|r| r["last_change"]["removed"] == 1);
	assert_eq!(name(), "renamed");
	assert_eq!(count(), "4");
	n.wait(|r| r["result"]["changed"] == false);
	assert_eq!(l.sql("SELECT count(*) FROM catalog.catalog_generation"), "6");
	l.borg(&["delete", "./repo::renamed"]);
	l.published(&n, 0);
	for t in ["node", "facts"] {
		assert_eq!(l.sql(&format!("SELECT count(*) FROM janus_browse.{t}")), "0");
	}
	assert_eq!(
		l.sql("SELECT files,folders,bytes,latest_ns FROM janus_browse.totals"),
		"0|0|0|"
	);
}
