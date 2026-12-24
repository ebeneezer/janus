// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, version::LIMIT};
use crate::janus_catalog::transport::Remote;
use axum::body::Bytes;
use http_body_util::{BodyExt, Limited};
use hyper::{Method, Request, StatusCode};
use tokio::time::{Duration, timeout};

pub(super) type Peer = (Remote, u64);
async fn request(peer: &Remote, method: Method, body: Bytes) -> Result<(u64, Bytes)> {
	timeout(Duration::from_secs(20), async {
		let req = Request::builder().uri("/api/release").method(method.clone());
		let response = peer.exchange(req, body.into()).await?;
		if method == Method::HEAD && response.status() == StatusCode::NOT_FOUND {
			return Ok((0, Bytes::new()));
		}
		if !matches!(response.status().as_u16(), 200 | 201 | 204) {
			return Err("release request rejected".into());
		}
		if method == Method::HEAD {
			let n = response
				.headers()
				.get("x-janus-release")
				.ok_or("missing release number")?;
			return Ok((n.to_str()?.parse()?, Bytes::new()));
		}
		let data = Limited::new(response.into_body(), LIMIT).collect().await?.to_bytes();
		Ok((0, data))
	})
	.await?
}

pub(super) async fn poll(peer: Remote) -> Option<Peer> {
	match request(&peer, Method::HEAD, Bytes::new()).await {
		Ok((n, _)) => Some((peer, n)),
		Err(_) => {
			tracing::warn!(host=%peer.address,"release poll failed");
			None
		}
	}
}
pub(super) async fn get(peer: &Remote) -> Result<Bytes> {
	Ok(request(peer, Method::GET, Bytes::new()).await?.1)
}
pub(super) async fn put(peer: &Remote, data: Bytes) {
	if request(peer, Method::PUT, data).await.is_err() {
		tracing::warn!(host=%peer.address,"release distribution failed")
	} else {
		tracing::info!(host=%peer.address,"distributed release")
	}
}
