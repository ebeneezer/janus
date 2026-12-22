// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, json, wire::valid_id};
use tokio_postgres::Client;

pub(super) async fn handle(db: &Client, host: &str, device: &str, op: Call) -> Result<Value> {
	match op {
		Call::Definitions { after } if after.is_empty() || valid_id(&after) => {
			let rows = db
				.query(
					"SELECT header FROM hive.definition WHERE server=$1 AND device=$2 AND id>$3 ORDER BY id LIMIT 50",
					&[&host, &device, &after],
				)
				.await?;
			return Ok(json!(rows.iter().map(|r| r.get::<_, Value>(0)).collect::<Vec<_>>()));
		}
		Call::Save { id, task }
			if valid_id(&id) && task.server == host && task.valid(std::time::UNIX_EPOCH.elapsed()?.as_millis() as u64) =>
		{
			db.execute(
				"INSERT INTO hive.definition AS d(server,device,id,header,body) VALUES($1,$2,$3,$4,$5)
 ON CONFLICT(server,device,id) DO UPDATE SET header=$4,body=$5",
				&[&host, &device, &id, &task.header(&id), &json!(task)],
			)
			.await?;
		}
		Call::Open { id } if valid_id(&id) => {
			let row = db
				.query_opt(
					"SELECT body FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3",
					&[&host, &device, &id],
				)
				.await?;
			return Ok(row.map_or(Value::Null, |r| r.get(0)));
		}
		Call::Remove { id } if valid_id(&id) => {
			db.execute(
				"DELETE FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3",
				&[&host, &device, &id],
			)
			.await?;
		}
		_ => return Err("invalid definition".into()),
	}
	Ok(Value::Null)
}
