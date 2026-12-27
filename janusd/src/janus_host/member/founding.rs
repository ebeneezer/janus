// SPDX-License-Identifier: GPL-3.0-or-later
//! Serialize a first invitation against admission, exclusions and replication.
use super::{File, Result, save};
use crate::janus_hive::invite::{View, make, visible};
use axum::body::Bytes;
use std::sync::Arc;

fn current() -> Result<File> {
	let file = File::load()?;
	let c = &file.cfg;
	if !c.clients.is_empty() || !c.replicas.is_empty() || c.name.is_empty() {
		return Err("already enrolled".into());
	}
	Ok(file)
}

async fn issue(addr: std::net::SocketAddr) -> Result<Arc<View>> {
	let guard = save::WRITER.lock().await;
	let file = current()?;
	if visible(&file.raw).is_none() {
		make(file.cfg, Some(file.raw.clone()), Some(addr))?;
	}
	let view = visible(&file.raw).ok_or("expired")?;
	drop(guard);
	Ok(view)
}

/// Check again after rendering. Never let a slow renderer publish a retired ticket.
pub(crate) async fn page(addr: std::net::SocketAddr) -> Result<Bytes> {
	let view = issue(addr).await?;
	let image = view.clone();
	let html = tokio::task::spawn_blocking(move || image.render())
		.await?
		.ok_or("invalid QR")?;
	let guard = save::WRITER.lock().await;
	if !visible(&current()?.raw).is_some_and(|active| Arc::ptr_eq(&view, &active)) {
		return Err("invitation closed".into());
	}
	drop(guard);
	Ok(html)
}
