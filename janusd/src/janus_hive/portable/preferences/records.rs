// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Result, Row, query_as, write};
use sqlx::query;

/// Read a wire profile from the SQL columns.
pub(super) fn decode((device, revision, issuer, layout): (String, i64, String, String)) -> Result<Row> {
	Ok(Row {
		device,
		revision,
		issuer,
		layout: serde_json::from_str(&layout)?,
	})
}
/// Load the current local profile.
pub(super) async fn get(db: &mut Db, d: &str) -> Result<Option<Row>> {
	query_as("SELECT device,revision,issuer,layout FROM js_preference WHERE device=?")
		.bind(d)
		.fetch_optional(db)
		.await?
		.map(decode)
		.transpose()
}
/// Replace an already validated profile.
pub(super) async fn put(db: &mut Db, row: &Row) -> Result<()> {
	query("REPLACE INTO js_preference(device,revision,issuer,layout) VALUES(?,?,?,?)")
		.bind(&row.device)
		.bind(row.revision)
		.bind(&row.issuer)
		.bind(serde_json::to_string(&row.layout)?)
		.execute(db)
		.await?;
	Ok(())
}
/// Apply the same bytewise issuer tiebreaker as PostgreSQL COLLATE "C".
pub(in crate::janus_hive) async fn merge(db: &mut Db, rows: &[Row]) -> Result<()> {
	let mut tx = write(db).await?;
	for row in rows {
		if get(&mut tx, &row.device)
			.await?
			.is_none_or(|v| (v.revision, &v.issuer) < (row.revision, &row.issuer))
		{
			put(&mut tx, row).await?;
		}
	}
	Ok(tx.commit().await?)
}
