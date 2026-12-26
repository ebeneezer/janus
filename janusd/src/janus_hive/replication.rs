// SPDX-License-Identifier: GPL-3.0-or-later
//! Pull from authenticated replicas.
use super::{Arc, Call, Remote, Result, Row, backend::Backend, pg_preferences, portable, session::Session};
use crate::{configuration::Server, janus_catalog::tls};
use std::time::Duration;

/// Start background synchronization with each known peer.
pub(super) fn start(cfg: &Server, db: Option<Arc<Backend>>, workers: &mut tokio::task::JoinSet<()>) -> Result<()> {
	for (name, addr) in &cfg.replicas {
		let peer = Remote::new(*addr, tls::outbound(cfg, name)?, None);
		let local = db.clone();
		let name = name.clone();
		workers.spawn(async move {
			let mut after = 0;
			loop {
				if super::members::sync(&peer, &name).await.is_err() {
					tracing::warn!("member sync deferred")
				}
				super::directory::observe(&peer, &name).await;
				if let Some(store) = &local
					&& pull(&peer, store).await.is_err()
				{
					tracing::warn!("profile synchronization deferred")
				}
				match super::notice::next(&peer, after).await {
					Ok(v) => after = v,
					Err(_) => {
						after = 0;
						tokio::time::sleep(Duration::from_secs(15)).await;
					}
				}
			}
		});
	}
	Ok(())
}
async fn pull(peer: &Remote, store: &Backend) -> Result<()> {
	let mut after = String::new();
	loop {
		let rows: Vec<Row> = serde_json::from_value(peer.call(&Call::Replicate { after: after.clone() }).await?)?;
		if rows.is_empty() {
			return Ok(());
		}
		let permit = store.permits.try_acquire()?;
		for row in &rows {
			if row.device <= after || row.revision < 1 || row.device.len() != 64 || !row.layout.valid() {
				return Err("invalid replication order".into());
			}
			after.clone_from(&row.device);
		}
		match store.open().await? {
			Session::Portable(mut db) => portable::preferences::merge(&mut db, &rows).await?,
			Session::Postgres(db) => {
				for row in &rows {
					pg_preferences::merge(&db, row).await?
				}
			}
		}
		drop(permit);
		if rows.len() < 64 {
			return Ok(());
		}
	}
}
