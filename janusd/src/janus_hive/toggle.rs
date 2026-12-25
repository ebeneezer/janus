// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, json};
use super::{portable::tasks::Key, session::Session};
/// Apply a revision-checked change to the disabled flag.
pub(super) async fn toggle(
	db: &mut Session,
	host: &str,
	device: &str,
	id: &str,
	r: i64,
	disabled: bool,
) -> Result<Value> {
	let db = match db {
		Session::Postgres(db) => db,
		Session::Portable(db) => return Key(host, device, id).toggle(db, r, disabled).await,
	};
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
