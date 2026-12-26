// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, json, wire::valid_id};
use super::{portable::tasks::Key, session::Session};

/// Validate a state transition and update the matching run.
pub(super) async fn change(db: &mut Session, host: &str, device: &str, op: Call) -> Result<Value> {
	let Call::Run {
		id,
		revision,
		before,
		after,
	} = op
	else {
		return Err("invalid operation".into());
	};
	if !valid_id(&id)
		|| !matches!(
			after["state"].as_str(),
			Some("waiting" | "running" | "complete" | "failed" | "stopped")
		)
		|| after.to_string().len()
			> 2048
				+ if after["changes"].is_object() {
					super::CHANGE_BYTES
				} else {
					0
				}
	{
		return Err("invalid state".into());
	}
	let db = match db {
		Session::Postgres(db) => db,
		Session::Portable(db) => return Key(host, device, &id).run(db, revision, before, after).await,
	};
	// Keep the server timestamp outside the client-owned run used for compare-and-swap.
	let stamp = if after["state"] == "complete" {
		json!({"completed_ms":chrono::Utc::now().timestamp_millis()})
	} else {
		json!({})
	};
	let n = db
		.execute(
			"UPDATE hive.definition SET header=jsonb_set(header - 'completed_ms','{run}',$6::jsonb) || $7::jsonb
 WHERE server=$1 AND device=$2 AND id=$3 AND COALESCE((header->>'revision')::bigint,0)=$4
 AND COALESCE(header->'run','null'::jsonb)=$5
 AND NOT COALESCE((body->>'disabled')::bool,false) AND body->'action'->>'kind' IN ('restore','backup')",
			&[&host, &device, &id, &revision, &before, &after, &stamp],
		)
		.await?;
	Ok(json!(n == 1))
}
