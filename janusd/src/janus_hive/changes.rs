// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, json};
use super::{portable::tasks::Key, session::Session};
use crate::janus_definition::Definition;
mod postgres;

/// An enabled edit schedules the backup even if the form omitted the start flag.
pub(super) fn activation(task: &Definition, rev: Option<i64>, requested: bool) -> bool {
	requested || rev.is_some() && !task.disabled && matches!(task.action, crate::janus_definition::Action::Backup { .. })
}

/// Use the same first deadline for editing and migration.
pub(super) fn first_run(task: &Definition) -> Value {
	let at = task
		.start_ms
		.unwrap_or_else(|| chrono::Utc::now().timestamp_millis() as u64);
	json!({"state":"waiting","due":at,"anchor":at})
}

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
	let activate = activation(&task, rev, activate);
	if activate && task.disabled || header["kind"] == "restore" && activate != (rev.is_some() && !task.disabled) {
		return Err("invalid activation".into());
	}
	if activate {
		header["run"] = first_run(&task);
	}
	let body = json!(task);
	let result = match db {
		Session::Postgres(db) => postgres::save(db, host, device, id, header, body, rev).await,
		Session::Portable(db) => Key(host, device, id).save(db, header, body, rev).await,
	};
	drop(leases);
	result
}
