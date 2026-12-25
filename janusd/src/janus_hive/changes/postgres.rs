// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, json};
use tokio_postgres::Client;

/// Persist both records under the current revision.
pub(super) async fn save(
	db: &Client,
	host: &str,
	device: &str,
	id: &str,
	mut header: Value,
	body: Value,
	rev: Option<i64>,
) -> Result<Value> {
	let changed = if let Some(r) = rev {
		header["revision"] = json!(r.checked_add(1).ok_or("revision overflow")?);
		db.execute(
			"UPDATE hive.definition SET header=$4,body=$5
 WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running'
 AND COALESCE((header->>'revision')::bigint,0)=$6
 AND header->>'kind'=$4::jsonb->>'kind'
 AND COALESCE((header->>'disabled')::bool,false)=($4::jsonb->>'disabled')::bool",
			&[&host, &device, &id, &header, &body, &r],
		)
		.await?
	} else {
		db.execute(
			"INSERT INTO hive.definition(server,device,id,header,body) VALUES($1,$2,$3,$4,$5)
 ON CONFLICT(server,device,id) DO NOTHING",
			&[&host, &device, &id, &header, &body],
		)
		.await?
	};
	Ok(json!(changed == 1))
}
