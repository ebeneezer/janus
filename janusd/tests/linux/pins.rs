// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(l: &Lab, n: &Node) {
	let query = include_str!("../../src/janus_catalog/pinned.sql");
	let pin = |params: &str| {
		l.sql(&format!(
			"SET bytea_output=escape; SET search_path=pg_catalog,janus_browse,catalog;PREPARE p AS {query}; EXECUTE p('sample','1',1,{params})"
		))
	};
	let folder = pin("'src',true,NULL,'',0");
	assert_eq!(folder.lines().count(), 3);
	assert!(!folder.contains("src/b"));
	let row = l.sql(
		"SELECT n.file_id,encode(a.borg_id,'hex'),m.item_no FROM
 janus_browse.node n JOIN catalog.file_version USING(file_id)
 JOIN catalog.member m USING(version_id) JOIN catalog.archive_block USING(block_id)
 JOIN janus_browse.published a USING(archive_id)
 WHERE path='src/sub/a' AND a.archive_id=1",
	);
	let fields = row.split('|').collect::<Vec<_>>();
	let [fid, h, pos] = fields.as_slice() else {
		panic!("{row}")
	};
	assert_eq!(
		pin(&format!("'src/sub/a',false,{fid},'{h}',{pos}")),
		format!("{h}|{pos}|src/sub/a|3|2000000000000000000")
	);
	assert_eq!(
		l.sql("SELECT bytes FROM janus_browse.latest JOIN janus_browse.node USING(file_id) WHERE path='src/sub/a'"),
		"5"
	);
	let seen = || l.sql("SELECT count(*) FROM catalog.file_version");
	let count = seen();
	l.borg(&["create", "./repo::clone", "src"]);
	assert_eq!(l.published(n, 3)["last_change"]["decoded"], 0);
	assert_eq!(seen(), count);
	assert_eq!(
		l.sql(
			"SELECT generations,convert_from(archive_name,'UTF8')
 FROM janus_browse.node JOIN janus_browse.latest USING(file_id)
 JOIN janus_browse.published USING(archive_id) WHERE path='src/sub/a'"
		),
		"3|clone"
	);
	l.borg(&["delete", "./repo::clone"]);
	l.published(n, 2);
}
