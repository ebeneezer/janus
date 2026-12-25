// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, Value, query, state};
use futures_util::TryStreamExt;
use sqlx::Row;

/// Protect database changes while a task is running.
pub(crate) async fn portable_idle(cfg: &Server) -> Result<bool> {
	let mut db = state(&cfg.database).await?;
	Ok(query("SELECT id FROM js_task WHERE server=? AND running=1 LIMIT 1")
		.bind(&cfg.name)
		.fetch_optional(&mut *db)
		.await?
		.is_none())
}

/// Check compact repository summaries across all devices.
pub(in crate::janus_hive) async fn referenced(cfg: &Server, name: &str) -> Result<bool> {
	let mut db = state(&cfg.database).await?;
	let mut rows = query("SELECT header FROM js_task WHERE server=?")
		.bind(&cfg.name)
		.fetch(&mut *db);
	while let Some(row) = rows.try_next().await? {
		let h: Value = serde_json::from_str(row.try_get(0)?)?;
		let repos = h["repos"].as_array().ok_or("missing repository summary")?;
		if repos.iter().any(|r| r == name) {
			return Ok(true);
		}
	}
	Ok(false)
}
