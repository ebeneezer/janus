// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, File, Result, Server, Value, install, timeout};
use crate::{
	janus_database as database,
	janus_hive::maintenance,
	janus_host::{access, create::jobs},
};
async fn check(new: &Server) -> Result<()> {
	if new.backup.compact_days > 0 || new.backup.prune_interval_days > 0 {
		maintenance::read(new).await.map_err(|_| "Check maintenance schema.")?;
	}
	Ok(())
}
pub(super) async fn commit(file: &File, text: &str, next: Server) -> Result<Value> {
	let old = &file.cfg;
	if old.database == next.database {
		check(&next).await?;
		return install(file, text, next).await;
	}
	let job = timeout(Duration::from_secs(2), jobs::LOCK.lock())
		.await
		.map_err(|_| "Maintenance running.")?;
	let leases = old
		.repositories
		.keys()
		.map(|k| access(k).try_write_owned().map_err(|_| "Repository busy."))
		.collect::<Result<Vec<_>>>()?;
	let gate = timeout(Duration::from_secs(1), database::CHANGE.write())
		.await
		.map_err(|_| "Task settings busy. Retry.")?;
	if !old.database.state.is_empty() {
		idle(old).await?;
	}
	database::setup(&next.database)
		.await
		.map_err(|_| "Check database login, CREATEDB, ownership and schemas.")?;
	idle(&next).await?;
	check(&next).await?;
	let result = install(file, text, next).await;
	drop((gate, leases, job));
	crate::janus_index::RECHECK.notify_one();
	result
}
async fn idle(c: &Server) -> Result<()> {
	if matches!(timeout(Duration::from_secs(2), database::idle(c)).await, Ok(Ok(true))) {
		Ok(())
	} else {
		Err("Check the state database and wait for tasks to finish.")
	}
}
