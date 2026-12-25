// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Row};
use tokio_postgres::Client;
/// Decode a PostgreSQL preference record.
pub(super) fn decode(r: &tokio_postgres::Row) -> Result<Row> {
	Ok(Row {
		device: r.try_get(0)?,
		revision: r.try_get(1)?,
		issuer: r.try_get(2)?,
		layout: serde_json::from_value(r.try_get(3)?)?,
	})
}
/// Accept newer versions from a validated peer batch.
pub(super) async fn merge(db: &Client, row: &Row) -> Result<()> {
	db.execute(
		"INSERT INTO hive.preference AS p(device,revision,issuer,layout) VALUES ($1,$2,$3,$4)
 ON CONFLICT(device) DO UPDATE SET revision=$2,issuer=$3,layout=$4
 WHERE (p.revision,p.issuer COLLATE \"C\") < ($2,$3::text COLLATE \"C\")",
		&[
			&row.device,
			&row.revision,
			&row.issuer,
			&serde_json::to_value(&row.layout)?,
		],
	)
	.await?;
	Ok(())
}
