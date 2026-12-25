// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Reader, Result, get, json};
use sqlx::{AnyConnection, Connection, QueryBuilder};

/// Archive inventory only. Equal timestamps must retain a stable ID order across pages.
pub(super) async fn check(db: &Reader, conn: &mut AnyConnection) -> Result<()> {
	let mut tx = conn.begin().await?;
	let (rid, oid): (i64, i64) = sqlx::query_as("SELECT rid,oid FROM j_archive WHERE aid=?")
		.bind("22".repeat(32))
		.fetch_one(&mut *tx)
		.await?;
	let mut rows = QueryBuilder::new("INSERT INTO j_archive(rid,oid,aid,title,started,ended,doc,meta) ");
	rows.push_values(0..101, |mut row, id| {
		row.push_bind(rid)
			.push_bind(oid)
			.push_bind(format!("{id:064x}"))
			.push_bind("archive")
			.push_bind(0_i64)
			.push_bind(0_i64)
			.push_bind("")
			.push_bind(vec![0_u8]);
	});
	rows.build().execute(&mut *tx).await?;
	sqlx::query("INSERT INTO j_gen(rid,generation,aid) SELECT rid,4,aid FROM j_archive WHERE started=0")
		.execute(&mut *tx)
		.await?;
	sqlx::query("UPDATE j_repo SET generation=4 WHERE rid=?")
		.bind(rid)
		.execute(&mut *tx)
		.await?;
	tx.commit().await?;
	let first = get(db, json!({"view":"archives"})).await?;
	assert_eq!(first["items"].as_array().unwrap().len(), 100);
	assert_eq!(first["more"], true);
	assert_eq!(first["items"][99]["id"], format!("{:064x}", 1));
	let last = get(db, json!({"view":"archives","offset":100,"generation":"4"})).await?;
	assert_eq!(last["items"].as_array().unwrap().len(), 1);
	assert_eq!(last["items"][0]["id"], "0".repeat(64));
	assert_eq!(last["more"], false);
	Ok(())
}
