// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, json};
use super::{portable::tasks::Key, session::Session};
use crate::janus_definition::Definition;
mod postgres;

/// Hold every selected repository lease until the save has completed.
pub(super) async fn save(
	db: &mut Session,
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
		if task.disabled || (rev.is_none() && header["kind"] != "backup") {
			return Err("invalid activation".into());
		}
		let at = task
			.start_ms
			.unwrap_or_else(|| chrono::Utc::now().timestamp_millis() as u64);
		header["run"] = json!({"state":"waiting","due":at,"anchor":at});
	}
	let body = json!(task);
	let result = match db {
		Session::Postgres(db) => postgres::save(db, host, device, id, header, body, (rev, activate)).await,
		Session::Portable(db) => Key(host, device, id).save(db, header, body, rev, activate).await,
	};
	drop(leases);
	result
}
