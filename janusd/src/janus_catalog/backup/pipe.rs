// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{Result, archive};
use crate::configuration::Server;
use axum::body::Body;
use futures_util::StreamExt;
use std::{io, path::Path, sync::Arc, time::Duration};
use tokio_util::io::{StreamReader, SyncIoBridge};
mod buffer;
#[cfg(target_os = "linux")]
mod capacity;
mod frames;
mod header;
mod upload;
mod writer;

pub(super) async fn send(
	path: &Path,
	id: String,
	device: (String, String),
	body: Body,
	c: Arc<Server>,
) -> Result<(u64, u64)> {
	let pin = c.borg_version.as_deref();
	let mimalloc = cfg!(target_env = "musl")
		&& pin == Some("2")
		&& std::env::var_os("PYTHONMALLOC").is_none()
		&& janusd::janus_borg::probe::probe_mimalloc().await;
	let v2 = mimalloc || archive::series(pin).await? == janusd::janus_borg::BorgSeries::V2_0B;
	let idle = Duration::from_secs(c.backup.idle_seconds.into());
	let chunks = futures_util::stream::unfold(body.into_data_stream(), move |mut stream| async move {
		let result = match tokio::time::timeout(idle, stream.next()).await {
			Ok(chunk) => chunk?.map_err(io::Error::other),
			Err(_) => Err(io::ErrorKind::TimedOut.into()),
		};
		Some((result, stream))
	});
	let input = SyncIoBridge::new(StreamReader::new(Box::pin(chunks)));
	let path = path.to_owned();
	tokio::task::spawn_blocking(move || {
		if archive::id(&path, v2).as_ref() != Some(&id) {
			return Err("wrong repository".into());
		}
		let mut cmd = upload::prepare(&path, &device.0, &device.1, &c, v2)?;
		if mimalloc {
			cmd.env("PYTHONMALLOC", "mimalloc");
		}
		// A queued client can disconnect before admission. Never start an empty import.
		let mut input = io::BufReader::with_capacity(131072, input);
		if io::BufRead::fill_buf(&mut input)?.is_empty() {
			return Err("No backup data.".into());
		}
		upload::commit(cmd, input, idle)
	})
	.await?
}

#[cfg(test)]
mod tests;
