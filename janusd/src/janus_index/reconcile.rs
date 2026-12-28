// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	CatalogStore, Postgres, Result, Telemetry, Value, json,
	source::{Cache, Mark, prepare},
};
use crate::configuration::Server;
use std::path::Path;
pub(super) async fn reconcile(
	c: &Server,
	name: &str,
	path: &Path,
	stats: &Telemetry,
	cache: &mut Cache,
	periodic: bool,
) -> Result<Value> {
	let db = &c.database;
	let store: &dyn CatalogStore = if db.portable() {
		&super::portable::Portable(db)
	} else {
		&Postgres(db)
	};
	let two = c.borg_version.as_deref() == Some("2");
	prepare(c, name, path).await?;
	let mark = Mark::read(path, two)?;
	if periodic && cache.fresh(name, &mark) {
		return Ok(json!({"changed":false,"cached":true}));
	}
	cache.expire(name);
	let result = store.reconcile(name, path, stats).await?;
	if result["rescan"] != true && Mark::read(path, two).is_ok_and(|now| now == mark) {
		cache.remember(name, mark);
	}
	Ok(result)
}
