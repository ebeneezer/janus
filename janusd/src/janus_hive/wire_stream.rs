// SPDX-License-Identifier: GPL-3.0-or-later
//! Bounded newline records. The deadline is passive and sends no requests.
use super::{Remote, Result};
use futures_util::TryStreamExt;
use http_body_util::BodyExt;
use std::io;
use tokio::{
	io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt},
	time::{Duration, timeout},
};
pub(super) const SILENCE: Duration = Duration::from_secs(60);
type Input = Box<dyn AsyncBufRead + Send + Unpin>;
pub(super) async fn open(peer: &Remote, path: &str) -> Result<(Input, Duration)> {
	let response = timeout(Duration::from_secs(8), peer.stream(hyper::Request::get(path), vec![])).await??;
	if !response.status().is_success() {
		return Err("stream unavailable".into());
	}
	let ping = response.extensions().get::<Duration>().copied().unwrap_or_default();
	let data = response.into_body().into_data_stream().map_err(io::Error::other);
	Ok((Box::new(tokio_util::io::StreamReader::new(data)), ping))
}
pub(super) async fn line(input: &mut Input, limit: u64) -> Result<Vec<u8>> {
	let mut data = Vec::new();
	timeout(SILENCE, input.take(limit).read_until(b'\n', &mut data)).await??;
	if data.last() != Some(&b'\n') {
		return Err("stream ended or message too large".into());
	}
	Ok(data)
}
