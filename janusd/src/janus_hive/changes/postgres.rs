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
	mode: (Option<i64>, bool),
) -> Result<Value> {
	let (rev, activate) = mode;
	let changed = if let Some(r) = rev {
		header["revision"] = json!(r.checked_add(1).ok_or("revision overflow")?);
		db.execute(
			"UPDATE hive.definition SET header=$4,body=$5
 WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running'
 AND COALESCE((header->>'revision')::bigint,0)=$6
 AND (NOT $7 OR (header->>'kind'=$4::jsonb->>'kind' AND NOT COALESCE((header->>'disabled')::bool,false)))",
			&[&host, &device, &id, &header, &body, &r, &activate],
		)
		.await?
	} else {
		db.execute(
			"INSERT INTO hive.definition AS d(server,device,id,header,body) VALUES($1,$2,$3,$4,$5)
 ON CONFLICT(server,device,id) DO UPDATE SET body=excluded.body,
 header=excluded.header || jsonb_build_object('revision',COALESCE((d.header->>'revision')::bigint,0)+1) WHERE NOT $6 AND d.header#>>'{run,state}' IS DISTINCT FROM 'running'",
			&[&host, &device, &id, &header, &body,&activate],
		)
		.await?
	};
	Ok(json!(changed == 1))
}
