// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, Meter, Result, output::Output};
use futures_util::TryStreamExt;
use http_body_util::BodyExt;
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
use std::{io, sync::atomic::Ordering::Relaxed};
use tokio_util::io::{StreamReader, SyncIoBridge};

pub(super) async fn restore(
	res: hyper::Response<hyper::body::Incoming>,
	m: Arc<Meter>,
	stats: Telemetry,
	target: String,
) -> Result<Option<super::Value>> {
	let count: usize = res.headers().get("x-entries").ok_or("No count")?.to_str()?.parse()?;
	let bytes: u64 = res.headers().get("x-size").ok_or("No size")?.to_str()?.parse()?;
	let clock = m.begin(bytes);
	let stream = StreamReader::new(res.into_body().into_data_stream().map_err(io::Error::other));
	let input = SyncIoBridge::new(stream);
	let run = m.clone();
	let record = stats.clone();
	let result = tokio::task::spawn_blocking(move || -> Result<Option<super::Value>> {
		m.check()?;
		let mut out = Output::new(target.as_ref())?;
		let mut a = tar::Archive::new(input);
		for entry in a.entries()? {
			m.check()?;
			super::unpack::entry(&mut out, entry?, &m)?;
		}
		io::copy(&mut a.into_inner(), &mut io::sink())?;
		if count != out.files.len() + out.folders.len() || bytes != m.bytes.load(Relaxed) {
			return Err("Incomplete transfer".into());
		}
		m.check()?;
		let start = std::time::Instant::now();
		let done = out.publish(&m);
		stats.record(
			Stage::RestoreWrite,
			start.elapsed(),
			m.files.load(Relaxed),
			bytes,
			done.is_err(),
		);
		done?;
		Ok(out.warnings(bytes))
	})
	.await?;
	let n = run.files.load(Relaxed);
	let b = run.bytes.load(Relaxed);
	record.record(Stage::RestoreReceive, clock.elapsed(), n, b, result.is_err());
	record.transfer(Flow::Restore, n, b);
	result
}
