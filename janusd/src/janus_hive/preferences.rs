// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, json, pg_preferences::decode};
use tokio_postgres::Client;

/// Read or write PostgreSQL device preferences.
pub(super) async fn handle(db: &Client, host: &str, id: &str, op: Call) -> Result<Value> {
	let rows = match op {
		Call::Replicate { after } => {
			let rows = db
				.query(
					"SELECT device,revision,issuer,layout FROM hive.preference
 WHERE device>$1 ORDER BY device LIMIT 64",
					&[&after],
				)
				.await?;
			return Ok(json!(rows.iter().map(decode).collect::<Result<Vec<_>>>()?));
		}
		Call::Preferences => {
			db.query(
				"SELECT device,revision,issuer,layout FROM hive.preference WHERE device=$1",
				&[&id],
			)
			.await?
		}
		Call::Update { layout, base } if layout.valid() && (0..i64::MAX - 1).contains(&base) => {
			db.query(
				"INSERT INTO hive.preference AS p(device,revision,issuer,layout)
 VALUES($1,$2::bigint+1,$3,$4)
 ON CONFLICT(device) DO UPDATE SET revision=greatest(p.revision,$2)+1,issuer=$3,layout=$4
 RETURNING device,revision,issuer,layout",
				&[&id, &base, &host, &json!(layout)],
			)
			.await?
		}
		_ => return Err("invalid preference operation".into()),
	};
	Ok(json!(rows.first().map(decode).transpose()?))
}
