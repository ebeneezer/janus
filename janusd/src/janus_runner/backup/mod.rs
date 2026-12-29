// SPDX-License-Identifier: GPL-3.0-or-later
//! Send verified backup streams.
mod admission;
mod changes;
pub(crate) mod estimate;
mod pack;
mod plan;
mod scan;
mod snapshot;
mod walk;
use super::{Arc, Meter, Remote, Result};
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
use std::{fs::File, path::Path, sync::atomic::Ordering::Relaxed};
use tokio_util::io::SyncIoBridge;

pub(super) async fn send(
	p: &Remote,
	repo: &str,
	paths: Vec<String>,
	m: Arc<Meter>,
	stats: Telemetry,
	task: &str,
) -> Result<Option<serde_json::Value>> {
	let (target, modern) = plan::target(p, repo).await?;
	let count = m.clone();
	let (paths, plan, compression) = tokio::task::spawn_blocking(move || -> Result<_> {
		let compression = crate::janus_client::stream_compression()?;
		let paths = scan::roots(paths)?;
		let plan = snapshot::Snapshot::scan(&paths, &count)?;
		Ok((paths, plan, compression))
	})
	.await??;
	let id = task.parse::<hyper::header::HeaderValue>()?;
	let pending = admission::open(
		|mut req| {
			req.headers_mut().insert("x-janus-task", id.clone());
			p.dispatch(req)
		},
		&target,
		&m,
	)
	.await;
	m.waiting_for_repo.store(false, Relaxed);
	let (writer, response) = pending?;
	tracing::info!(?compression, "starting backup upload");
	let clock = m.begin(plan.count.bytes);
	let meter = m.clone();
	let job = tokio::task::spawn_blocking(move || {
		pack::write(
			paths,
			plan,
			&meter,
			compression.encode(SyncIoBridge::new(writer), &meter.savings)?,
			modern,
		)
	});
	let response = response.await;
	let sent = job.await?;
	let n = m.files.load(Relaxed);
	let bytes = m.bytes.load(Relaxed);
	let ok = response.is_ok_and(|r| r.status() == hyper::StatusCode::CREATED);
	stats.record(Stage::BackupSend, clock.elapsed(), n, bytes, !ok);
	stats.transfer(Flow::Backup, n, bytes);
	let changes = sent?;
	if !ok {
		return Err("Backup not confirmed. Check the server and archive list.".into());
	}
	Ok(changes)
}
