// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, json};
use crate::janus_definition::Definition;
use tokio_postgres::Client;

pub(super) async fn save(
	db: &Client,
	host: &str,
	device: &str,
	id: &str,
	task: Definition,
	rev: Option<i64>,
) -> Result<Value> {
	let mut header = task.header(id);
	header["revision"] = json!(1);
	let body = json!(task);
	let changed = if let Some(r) = rev {
		header["revision"] = json!(r.checked_add(1).ok_or("revision overflow")?);
		db.execute(
			"UPDATE hive.definition SET header=$4,body=$5
 WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running' AND COALESCE((header->>'revision')::bigint,0)=$6",
			&[&host, &device, &id, &header, &body, &r],
		)
		.await?
	} else {
		db.execute(
			"INSERT INTO hive.definition AS d(server,device,id,header,body) VALUES($1,$2,$3,$4,$5)
 ON CONFLICT(server,device,id) DO UPDATE SET body=excluded.body,
 header=excluded.header || jsonb_build_object('revision',COALESCE((d.header->>'revision')::bigint,0)+1) WHERE d.header#>>'{run,state}' IS DISTINCT FROM 'running'",
			&[&host, &device, &id, &header, &body],
		)
		.await?
	};
	Ok(json!(changed == 1))
}

pub(super) async fn toggle(db: &Client, host: &str, device: &str, id: &str, r: i64, disabled: bool) -> Result<Value> {
	let changed = db
		.execute(
			"UPDATE hive.definition SET
 header=header || jsonb_build_object('disabled',$4::boolean,'revision',$5::bigint+1),
 body=body || jsonb_build_object('disabled',$4::boolean)
 WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running' AND COALESCE((header->>'revision')::bigint,0)=$5",
			&[&host, &device, &id, &disabled, &r],
		)
		.await?;
	Ok(json!(changed == 1))
}
