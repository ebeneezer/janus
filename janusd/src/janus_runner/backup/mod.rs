// SPDX-License-Identifier: GPL-3.0-or-later
//! Send verified backup streams.
mod admission;
mod changes;
pub(crate) mod estimate;
mod pack;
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
) -> Result<Option<serde_json::Value>> {
	let target = plan(p, repo).await?;
	let count = m.clone();
	let (paths, plan) = tokio::task::spawn_blocking(move || -> Result<_> {
		let paths = scan::roots(paths)?;
		let plan = snapshot::Snapshot::scan(&paths, &count)?;
		Ok((paths, plan))
	})
	.await??;
	let pending = admission::open(|req| p.dispatch(req), &target, &m).await;
	m.waiting_for_repo.store(false, Relaxed);
	let (writer, response) = pending?;
	let clock = m.begin(plan.count.bytes);
	let meter = m.clone();
	let job = tokio::task::spawn_blocking(move || pack::write(paths, plan, &meter, SyncIoBridge::new(writer)));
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
async fn plan(p: &Remote, repo: &str) -> Result<String> {
	let route = format!("/api/backup/{repo}");
	let request = hyper::Request::get(&route);
	let format = p
		.send(request, vec![])
		.await
		.map_err(|_| "Backup destination unavailable.")?;
	if format != crate::janus_catalog::backup::wire::VERSION {
		return Err("Update the Janus server before backing up.".into());
	}
	Ok(route)
}
