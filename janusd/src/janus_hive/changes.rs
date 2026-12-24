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
	activate: bool,
) -> Result<Value> {
	let mut header = task.header(id);
	let leases = header["repos"]
		.as_array()
		.ok_or("missing repositories")?
		.iter()
		.map(|repo| {
			crate::janus_host::access(repo.as_str().ok_or("invalid repository")?)
				.try_read_owned()
				.map_err(|_| "repository busy")
		})
		.collect::<std::result::Result<Vec<_>, _>>()?;
	header["revision"] = json!(1);
	if activate {
		if task.disabled || rev.is_some() || header["kind"] != "backup" {
			return Err("invalid activation".into());
		}
		let at = task
			.start_ms
			.unwrap_or_else(|| chrono::Utc::now().timestamp_millis() as u64);
		header["run"] = json!({"state":"waiting","due":at,"anchor":at});
	}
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
 header=excluded.header || jsonb_build_object('revision',COALESCE((d.header->>'revision')::bigint,0)+1) WHERE NOT $6 AND d.header#>>'{run,state}' IS DISTINCT FROM 'running'",
			&[&host, &device, &id, &header, &body,&activate],
		)
		.await?
	};
	drop(leases);
	Ok(json!(changed == 1))
}
