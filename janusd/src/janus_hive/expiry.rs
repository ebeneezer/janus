// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Value, backend::Backend};
use super::{portable, session::Session};
use crate::janus_catalog::generation::Versions;

/// Signal a new catalog publication.
pub(crate) static PUBLISHED: tokio::sync::Notify = tokio::sync::Notify::const_new();
#[cfg(test)]
mod tests;

/// Return true only for a confirmed generation mismatch.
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
async fn sweep(store: &Backend) -> Result<()> {
	let mut db = store.open().await?;
	let pg = match &mut db {
		Session::Postgres(pg) => pg,
		Session::Portable(sql) => return portable::sweep::sweep(store, sql).await,
	};
	let rows = pg
		.query(
			"SELECT device,body FROM hive.draft WHERE server=$1 AND body->'marks' <> '[]'::jsonb",
			&[&store.name],
		)
		.await?;
	if !rows.is_empty() {
		let versions = store.versions().await?;
		for row in rows {
			let body = row.get(1);
			if stale(&body, &store.name, &versions) {
				db.discard(&store.name, row.get(0), &body).await?
			}
		}
	}
	Ok(())
}
/// Remove stale drafts on startup and each publication.
pub(super) async fn watch(store: std::sync::Arc<Backend>) {
	loop {
		if sweep(&store).await.is_err() {
			tracing::warn!("draft generation check deferred")
		}
		PUBLISHED.notified().await;
	}
}
