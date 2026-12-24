// SPDX-License-Identifier: GPL-3.0-or-later
//! Poll trusted, certificate-bound peers, including when clients are offline.
use super::{
	Arc, Call, Remote, Result, Row,
	backend::{Backend, merge},
};
use crate::{configuration::Server, janus_catalog::tls};
use std::time::Duration;

pub(super) fn start(cfg: &Server, db: Arc<Backend>, workers: &mut tokio::task::JoinSet<()>) -> Result<()> {
	for (name, addr) in &cfg.replicas {
		let peer = Remote {
			address: *addr,
			tls: tls::outbound(cfg, name)?,
		};
		let local = db.clone();
		workers.spawn(async move {
			let mut after = 0;
			loop {
				if super::members::sync(&peer).await.is_err() {
					tracing::warn!("member sync deferred")
				}
				if pull(&peer, &local).await.is_err() {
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
		let db = store.open().await?;
		for row in &rows {
			if row.device <= after {
				return Err("invalid replication order".into());
			}
			merge(&db, row).await?;
			after.clone_from(&row.device);
		}
		drop(permit);
		if rows.len() < 64 {
			return Ok(());
		}
	}
}
