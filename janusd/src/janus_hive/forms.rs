// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value};
use tokio_postgres::Client;

pub(super) async fn handle(db: &Client, host: &str, device: &str, op: Call) -> Result<Value> {
	match op {
		Call::Draft => {
			let row = db
				.query_opt(
					"SELECT body FROM hive.draft WHERE server=$1 AND device=$2",
					&[&host, &device],
				)
				.await?;
			return Ok(row.map_or(Value::Null, |r| r.get(0)));
		}
		Call::StoreDraft { body } if body.is_null() => {
			db.execute(
				"DELETE FROM hive.draft WHERE server=$1 AND device=$2",
				&[&host, &device],
			)
			.await?;
		}
		Call::StoreDraft { body }
			if body["schema_version"] == 1
				&& body["server"] == host
				&& body["marks"].is_array()
				&& body["forms"].is_array() =>
		{
			db.execute(
				"INSERT INTO hive.draft(server,device,body) VALUES($1,$2,$3)
 ON CONFLICT(server,device) DO UPDATE SET body=$3",
				&[&host, &device, &body],
			)
			.await?;
		}
		_ => return Err("invalid draft".into()),
	}
	Ok(Value::Null)
}
