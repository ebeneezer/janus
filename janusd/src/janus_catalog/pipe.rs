// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, archive, devices::Counter};
mod contents;
mod lease;
mod select;
mod source;
use axum::{
	body::{Body, Bytes},
	response::Response,
};
use futures_util::StreamExt;
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
pub(super) use lease::leases;
use std::{io, path::PathBuf, time::Instant};
use tokio_util::io::{ReaderStream, SyncIoBridge};
type Rows = Vec<(i64, Vec<u8>, Option<i64>)>;
type Group = (PathBuf, String, Rows);

pub(super) async fn run(
	data: (Vec<Group>, Vec<tokio::sync::OwnedRwLockReadGuard<()>>),
	pin: Option<&str>,
	count: usize,
	size: u64,
	stats: Telemetry,
	peer: Counter,
) -> Result<Response> {
	let start = Instant::now();
	let v2 = archive::series(pin).await? == janusd::janus_borg::BorgSeries::V2_0B;
	let (reader, writer) = tokio::io::duplex(524288);
	let worker = tokio::task::spawn_blocking(move || {
		let _leases = data.1;
		contents::export(data.0, v2, SyncIoBridge::new(writer))
	});
	let stream = ReaderStream::with_capacity(reader, 131072);
	let check = futures_util::stream::once(async move {
		let failed = !matches!(worker.await, Ok(Ok(())));
		stats.record(Stage::BorgRead, start.elapsed(), count as u64, size, failed);
		if failed {
			return Err(io::Error::other("Borg read failed"));
		}
		stats.transfer(Flow::Restore, count as u64, size);
		peer.0.add(start.elapsed(), count as u64, size, false);
		Ok(Bytes::new())
	});
	Ok(Response::builder()
		.header("content-type", "application/x-tar")
		.header("x-entries", count)
		.header("x-size", size)
		.body(Body::from_stream(stream.chain(check)))?)
}
