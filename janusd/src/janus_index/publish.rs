// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Client, Inventory, Result};
/// Hold the allocator lock for this writer connection.
pub async fn lock(db: &Client, name: &str, identity: &str) -> Result<(i32, String)> {
	let ok: bool = db
		.query_one("SELECT pg_try_advisory_lock(656908733)", &[])
		.await?
		.get(0);
	if !ok {
		return Err("writer busy".into());
	}
	db.batch_execute("SELECT 1 FROM janus_browse.tip LIMIT 0").await?;
	db.execute(
		"INSERT INTO catalog.repository
 SELECT coalesce(max(repo_id),0)+1,$1,decode($2,'hex'),''::bytea FROM catalog.repository
 ON CONFLICT(name) DO NOTHING",
		&[&name, &identity],
	)
	.await?;
	let r = db
		.query_opt(
			"SELECT repo_id,encode(manifest_id,'hex') FROM catalog.repository WHERE name=$1 AND borg_id=decode($2,'hex')",
			&[&name, &identity],
		)
		.await?
		.ok_or("repository identity changed")?;
	Ok((r.get(0), r.get(1)))
}

/// Switch the visible generation and its projections in one commit.
pub async fn apply(db: &mut Client, rid: i32, prior: &str, inv: &Inventory, source: &super::Source) -> Result<i64> {
	let tx = db.transaction().await?;
	tx.batch_execute(include_str!("stage.sql")).await?;
	let row = tx
		.query_one(include_str!("head.sql"), &[&rid, &prior, &inv.1, &inv.2])
		.await?;
	let removed = row.get(0);
	if row.get::<_, i64>(1) != inv.2.len() as i64 {
		return Err("inventory mismatch".into());
	}
	tx.batch_execute(concat!(
		include_str!("publish.sql"),
		"\n",
		include_str!("motion.sql"),
		"\n",
		include_str!("affected.sql"),
		"\n",
		include_str!("nodes.sql"),
		"\n",
		include_str!("parents.sql"),
		"\n",
		include_str!("totals.sql"),
		"\n",
		include_str!("clock_scope.sql"),
		"\n",
		include_str!("clocks.sql"),
		"\n",
		include_str!("labels.sql"),
		"\n",
		include_str!("facts.sql"),
		"\n",
		include_str!("criteria.sql")
	))
	.await?;
	source.check()?;
	tx.commit().await?;
	Ok(removed)
}
