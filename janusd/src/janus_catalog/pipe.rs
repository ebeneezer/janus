// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, devices::Counter};
mod lease;
use axum::{
	body::{Body, Bytes},
	response::Response,
};
use futures_util::StreamExt;
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
pub(super) use lease::leases;
use std::{io, process::Stdio, time::Instant};
use tokio::{io::AsyncWriteExt, process::Command};
use tokio_util::io::ReaderStream;

pub(super) async fn run(
	data: (Vec<u8>, Vec<tokio::sync::OwnedRwLockReadGuard<()>>),
	count: usize,
	size: u64,
	stats: Telemetry,
	peer: Counter,
) -> Result<Response> {
	let start = Instant::now();
	let leases = data.1;
	let data = data.0;
	let mut cmd = Command::new("python3");
	cmd.args(["-I", "-c", include_str!("../janus_runner/reader.py")])
		.env("BORG_BASE_DIR", std::env::temp_dir());
	let pass = super::credential("borg-pass")?;
	if pass.is_file() {
		cmd.env("BORG_PASSCOMMAND", format!("cat {}", pass.display()));
	}
	let mut child = cmd
		.kill_on_drop(true)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()?;
	child.stdin.take().unwrap().write_all(&data).await?;
	let stream = ReaderStream::with_capacity(child.stdout.take().unwrap(), 131072);
	let check = futures_util::stream::once(async move {
		let _hold = leases;
		let failed = !child.wait().await?.success();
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
