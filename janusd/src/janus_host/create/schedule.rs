// SPDX-License-Identifier: GPL-3.0-or-later
//! Recompute deadlines on live changes. No cron files or service restarts.
use super::{Server, jobs};
use crate::janus_hive::maintenance as db;
use serde_json::json;
use tokio::time::{Duration, sleep};

pub(crate) async fn maintenance() {
	tokio::spawn(super::super::cleanup::daily());
	let mut rx = super::super::ACTIVE.subscribe();
	loop {
		let cfg = rx.borrow_and_update().clone();
		let wait = if let Some(c) = cfg {
			match plan(&c).await {
				Ok(n) => n,
				Err(e) => {
					tracing::warn!(%e,"maintenance schedule unavailable");
					300
				}
			}
		} else {
			86400
		};
		tokio::select! {_=rx.changed()=>{},_=sleep(Duration::from_secs(wait))=>{}}
	}
}
async fn plan(c: &Server) -> Result<u64, crate::BoxError> {
	let p = &c.backup;
	let prune = if p.prune_days > 0 { p.prune_interval_days } else { 0 };
	if c.database.backend.is_none() || c.borg_version.is_none() {
		return Ok(86400);
	}
	let mut next = i64::MAX;
	for (job, days) in [("prune", prune), ("compact", p.compact_days)] {
		let guard = jobs::LOCK.lock().await;
		let activity = crate::janus_activity::begin().await;
		if super::super::ACTIVE.borrow().as_ref() != Some(c) {
			break;
		}
		let now = chrono::Utc::now().timestamp();
		let (due, run) = db::claim(c, job, days, now).await?;
		if days > 0 {
			next = next.min(due);
		}
		if run {
			perform(c, job, false).await
		}
		drop((guard, activity));
	}
	Ok((next - chrono::Utc::now().timestamp()).clamp(1, 86400) as u64)
}
pub(super) async fn perform(c: &Server, job: &str, manual: bool) {
	let data = jobs::run(c, job == "compact", manual)
		.await
		.unwrap_or_else(|e| json!({"error":e,"time":chrono::Utc::now().timestamp()}));
	if let Err(e) = db::save(c, job, data).await {
		tracing::warn!(%e,"cannot store maintenance report")
	}
}
