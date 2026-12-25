// SPDX-License-Identifier: GPL-3.0-or-later
//! Build and verify the projection in the same transaction as publication.
use super::*;
pub(crate) async fn project(c: &mut Db, rid: i64) -> Result<()> {
	query("DELETE FROM j_node WHERE oid IN (SELECT oid FROM j_origin WHERE rid=?)")
		.bind(rid)
		.execute(&mut *c)
		.await?;
	// MySQL 8.4 can reuse a stale recursive CTE on the second execution.
	query(include_str!("project.sql"))
		.persistent(false)
		.bind(rid)
		.bind(rid)
		.execute(&mut *c)
		.await?;
	// Fail closed on recursion limits. Every non-root node contributes once,
	// and every published entry must be represented, including old versions.
	let (expected, versions, balance): (i64, i64, i64) = sqlx::query_as(
		"SELECT (SELECT COUNT(*) FROM j_repo r JOIN j_gen g USING(rid,generation)
 JOIN j_entry e USING(rid,aid) WHERE r.rid=?),
 CAST(COALESCE(SUM(n.versions),0) AS SIGNED),
 CAST(COALESCE(SUM(CASE WHEN f.pid IS NULL THEN n.files+n.folders ELSE -1 END),0) AS SIGNED)
 FROM j_origin o JOIN j_file f USING(oid) JOIN j_node n USING(fid) WHERE o.rid=?",
	)
	.bind(rid)
	.bind(rid)
	.fetch_one(c)
	.await?;
	if versions != expected || balance != 0 {
		return Err(format!("incomplete projection: expected {expected}, got {versions}, balance {balance}").into());
	}
	Ok(())
}
