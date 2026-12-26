// SPDX-License-Identifier: GPL-3.0-or-later
//! Migrate enabled backup edits missing their initial run. Never infer restore consent.
use super::{Call, Result, Value, backend::Backend, changes, run, session::Session};
use crate::{
	configuration::Server,
	janus_definition::{Action, Definition},
};

/// Reuse the normal revision and run comparison, including after interrupted upgrades.
pub(crate) async fn recover(c: &Server) -> Result<()> {
	let host = &c.name;
	let mut db = Backend::new(c)?.open().await?;
	let rows: Vec<(String, String, Value)> = match &mut db {
		Session::Postgres(p) => p
			.query(
				"SELECT device,id,header FROM hive.definition WHERE server=$1 AND NOT header ? 'run' AND header->>'kind'='backup'",
				&[host],
			)
			.await?
			.iter()
			.map(|r| (r.get(0), r.get(1), r.get(2)))
			.collect(),
		Session::Portable(p) => sqlx::query_as::<_, (String, String, String)>(
			"SELECT device,id,header FROM js_task WHERE server=? AND running=0 AND completed=0",
		)
		.bind(host)
		.fetch_all(&mut **p)
		.await?
		.into_iter()
		.map(|(d, id, h)| Ok((d, id, serde_json::from_str(&h)?)))
		.collect::<Result<_>>()?,
	};
	for (device, id, h) in rows {
		let Some(revision) = h["revision"].as_i64().filter(|r| *r > 1) else {
			continue;
		};
		if h["kind"] != "backup" || h["disabled"] != false || h.get("run").is_some() {
			continue;
		}
		let body = db.task(host, &device, &id).await?;
		// Toggling writes an explicit flag. A saved enabled definition omits it.
		if body.is_null() || body.get("disabled").is_some() {
			continue;
		}
		let task: Definition = serde_json::from_value(body)?;
		if task.server == *host && matches!(task.action, Action::Backup { .. }) && task.valid(0) {
			let op = Call::Run {
				id,
				revision,
				before: Value::Null,
				after: changes::first_run(&task),
			};
			run::change(&mut db, host, &device, op).await?;
		}
	}
	Ok(())
}
