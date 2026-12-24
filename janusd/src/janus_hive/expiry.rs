// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, backend::Backend};
use crate::janus_catalog::generation::{self, Versions};
use tokio_postgres::Client;

pub(crate) static PUBLISHED: tokio::sync::Notify = tokio::sync::Notify::const_new();
#[cfg(test)]
mod tests;

pub(super) fn stale(body: &Value, server: &str, current: &Versions) -> bool {
	if body["schema_version"] != 1 || body["server"] != server {
		return false;
	}
	body["marks"].as_array().into_iter().flatten().any(|mark| {
		let Some(key) = mark[0].as_str() else { return false };
		let Ok((host, repo, saved, _, _)) = serde_json::from_str::<(String, String, String, i32, String)>(key) else {
			return false;
		};
		host == server && saved.parse::<i64>().is_ok_and(|n| n > 0) && current.get(&repo).is_some_and(|now| *now != saved)
	})
}
pub(super) async fn remove(db: &Client, server: &str, device: &str, body: &Value) -> Result<()> {
	db.execute(
		"DELETE FROM hive.draft WHERE server=$1 AND device=$2 AND body=$3",
		&[&server, &device, body],
	)
	.await?;
	Ok(())
}
async fn sweep(store: &Backend) -> Result<()> {
	let db = store.open().await?;
	let rows = db
		.query(
			"SELECT device,body FROM hive.draft WHERE server=$1 AND body->'marks' <> '[]'::jsonb",
			&[&store.name],
		)
		.await?;
	if !rows.is_empty() {
		let versions = generation::current(&store.reader).await?;
		for row in rows {
			let body = row.get(1);
			if stale(&body, &store.name, &versions) {
				remove(&db, &store.name, row.get(0), &body).await?
			}
		}
	}
	Ok(())
}
pub(super) async fn watch(store: std::sync::Arc<Backend>) {
	loop {
		if sweep(&store).await.is_err() {
			tracing::warn!("draft generation check deferred")
		}
		PUBLISHED.notified().await;
	}
}
