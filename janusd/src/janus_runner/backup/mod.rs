// SPDX-License-Identifier: GPL-3.0-or-later
//! Write framed file data to a bounded pipe. A clean end marker precedes commit.
pub(crate) mod estimate;
mod pack;
mod scan;
mod walk;
use super::{Arc, Meter, Remote, Result};
use axum::body::Body;
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
use std::{fs::File, path::Path, sync::atomic::Ordering::Relaxed};
use tokio_util::io::{ReaderStream, SyncIoBridge};

pub(super) async fn send(p: &Remote, repo: &str, paths: Vec<String>, m: Arc<Meter>, stats: Telemetry) -> Result<()> {
	let target = plan(p, repo).await?;
	let count = m.clone();
	let (paths, plan) = tokio::task::spawn_blocking(move || -> Result<_> {
		let paths = scan::roots(paths)?;
		let plan = scan::Count::scan(&paths, &count)?;
		Ok((paths, plan))
	})
	.await??;
	m.total.store(plan.bytes, Relaxed);
	let meter = m.clone();
	let (reader, writer) = tokio::io::duplex(524288);
	let job = tokio::task::spawn_blocking(move || pack::write(paths, plan, &meter, SyncIoBridge::new(writer)));
	let req = hyper::Request::post(target).header("Content-Type", "application/octet-stream");
	let body = Body::from_stream(ReaderStream::with_capacity(reader, 131072));
	let response = p.exchange(req, body).await;
	let sent = job.await?;
	let n = m.files.load(Relaxed);
	let bytes = m.bytes.load(Relaxed);
	let ok = response.is_ok_and(|r| r.status() == hyper::StatusCode::CREATED);
	stats.record(Stage::BackupSend, m.start.elapsed(), n, bytes, !ok);
	stats.transfer(Flow::Backup, n, bytes);
	sent?;
	if !ok {
		return Err("Backup not confirmed. Check the server and archive list.".into());
	}
	Ok(())
}
async fn plan(p: &Remote, repo: &str) -> Result<String> {
	let route = format!("/api/backup/{repo}");
	let request = hyper::Request::get(&route);
	p.send(request, vec![])
		.await
		.map_err(|_| "Backup destination unavailable.")?;
	Ok(route)
}
