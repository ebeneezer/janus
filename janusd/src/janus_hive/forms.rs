// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, backend::Backend, expiry};
use crate::janus_catalog::generation;
use tokio_postgres::Client;

pub(super) async fn handle(db: &Client, store: &Backend, device: &str, op: Call) -> Result<Value> {
	let host = store.name.as_str();
	match op {
		Call::Draft => {
			let row = db
				.query_opt(
					"SELECT body FROM hive.draft WHERE server=$1 AND device=$2",
					&[&host, &device],
				)
				.await?;
			let body = row.map_or(Value::Null, |r| r.get(0));
			if marked(&body) && expiry::stale(&body, host, &generation::current(&store.reader).await?) {
				expiry::remove(db, host, device, &body).await?;
				return Ok(Value::Null);
			}
			return Ok(body);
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
			if marked(&body) && expiry::stale(&body, host, &generation::current(&store.reader).await?) {
				return Ok(Value::Null);
			}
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
fn marked(body: &Value) -> bool {
	body["marks"].as_array().is_some_and(|v| !v.is_empty())
}
