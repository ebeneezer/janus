// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use http_body_util::{BodyExt, Limited};
use serde_json::Value;
use std::{
	net::SocketAddr,
	time::{Duration, Instant},
};
use tokio::net::TcpStream;
pub(super) async fn connect(address: SocketAddr) -> Result<(TcpStream, Duration)> {
	let start = Instant::now();
	let stream = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(address)).await??;
	Ok((stream, start.elapsed()))
}
pub(super) async fn decode(res: hyper::Response<hyper::body::Incoming>) -> Result<Value> {
	if !res.status().is_success() {
		return Err("peer rejected request".into());
	}
	let latency = res.extensions().get::<Duration>().copied();
	let body = Limited::new(res.into_body(), 4194304).collect().await?.to_bytes();
	let mut data: Value = serde_json::from_slice(&body)?;
	if let Some(t) = latency
		&& let Some(map) = data.as_object_mut()
	{
		map.insert("ping_ms".into(), (t.as_secs_f64() * 1000.).into());
	}
	Ok(data)
}
