// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, json, wire::valid_id};
use tokio_postgres::Client;

pub(super) async fn handle(db: &Client, host: &str, device: &str, op: Call) -> Result<Value> {
	match op {
		Call::Run { .. } => super::run::change(db, host, device, op).await,
		Call::Definitions { after } if after.is_empty() || valid_id(&after) => {
			let rows = db
				.query(
					"SELECT header FROM hive.definition WHERE server=$1 AND device=$2 AND id>$3 ORDER BY id LIMIT 50",
					&[&host, &device, &after],
				)
				.await?;
			Ok(json!(rows.iter().map(|r| r.get::<_, Value>(0)).collect::<Vec<_>>()))
		}
		Call::Save { id, task, revision }
			if valid_id(&id) && task.server == host && task.valid(std::time::UNIX_EPOCH.elapsed()?.as_millis() as u64) =>
		{
			super::changes::save(db, host, device, &id, task, revision).await
		}
		Call::Toggle { id, revision, disabled } if valid_id(&id) => {
			super::changes::toggle(db, host, device, &id, revision, disabled).await
		}
		Call::Open { id } if valid_id(&id) => {
			let row = db
				.query_opt(
					"SELECT body FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3",
					&[&host, &device, &id],
				)
				.await?;
			Ok(row.map_or(Value::Null, |r| r.get(0)))
		}
		Call::Remove { id, revision } if valid_id(&id) => {
			let count = db
				.execute(
					"DELETE FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running'
 AND ($4::bigint IS NULL OR COALESCE((header->>'revision')::bigint,0)=$4)",
					&[&host, &device, &id, &revision],
				)
				.await?;
			Ok(json!(count == 1 || revision.is_none()))
		}
		_ => Err("invalid definition".into()),
	}
}
