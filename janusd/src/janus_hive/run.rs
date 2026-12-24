// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, json, wire::valid_id};
use tokio_postgres::Client;

pub(super) async fn change(db: &Client, host: &str, device: &str, op: Call) -> Result<Value> {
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
		|| after.to_string().len() > 2048
	{
		return Err("invalid state".into());
	}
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
