// SPDX-License-Identifier: GPL-3.0-or-later
//! Reuse the SQL sources without psql or intermediate commits on fresh databases.
macro_rules! scripts {
	($($name:literal),+) => {[$(include_str!(concat!("../../../sql/",$name,".sql"))),+].join("\n")};
}
fn atomic(sql: &str) -> String {
	sql.lines()
		.filter(|s| {
			!matches!(
				s.trim(),
				"BEGIN;" | "BEGIN ISOLATION LEVEL REPEATABLE READ;" | "COMMIT;"
			)
		})
		.collect::<Vec<_>>()
		.join("\n")
}
pub(super) fn state() -> String {
	atomic(include_str!("../../../sql/state.sql"))
}

pub(super) fn catalog() -> String {
	let sql = scripts!(
		"catalog/01-core",
		"catalog/02-data",
		"catalog/03-keys",
		"catalog/04-generation",
		"browse/01-snapshot",
		"browse/02-tree",
		"browse/03-attributes",
		"browse/04-facts",
		"browse/05-order",
		"browse/06-blocks",
		"browse/07-criteria",
		"browse/08-latest",
		"browse/09-totals",
		"indexer/lookup",
		"indexer/projection",
		"indexer/clocks",
		"indexer/erase_versions",
		"indexer/erase_projection",
		"indexer/erase_contents",
		"indexer/erase_managed"
	);
	atomic(&sql)
		.replace("CREATE INDEX CONCURRENTLY", "CREATE INDEX")
		.replace(
			"\\ir ../../src/janus_index/clocks.sql",
			include_str!("../../janus_index/clocks.sql"),
		)
}

#[test]
fn transactional_scripts() {
	for sql in [catalog(), state()] {
		assert!(!sql.contains("\\ir "));
		assert!(!sql.contains("INDEX CONCURRENTLY"));
		assert!(
			!sql
				.lines()
				.any(|s| s.starts_with("BEGIN ") || matches!(s.trim(), "COMMIT;" | "BEGIN;"))
		);
	}
}
