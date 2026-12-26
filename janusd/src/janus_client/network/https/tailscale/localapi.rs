// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use http_body_util::{BodyExt, Empty, Limited};
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use hyper_util::rt::TokioIo;
use std::{
	os::unix::fs::{FileTypeExt, MetadataExt},
	time::Duration,
};
use tokio::{net::UnixStream, time::timeout};

const SOCKET: &str = "/run/tailscale/tailscaled.sock";

/// Authenticate the socket and the connected peer before sending the request.
pub(super) async fn get(path: &str, seconds: u64) -> Result<Bytes> {
	timeout(Duration::from_secs(seconds), async {
		let metadata = tokio::fs::symlink_metadata(SOCKET).await?;
		if metadata.uid() != 0 || !metadata.file_type().is_socket() {
			return Err("untrusted Tailscale socket".into());
		}
		let socket = UnixStream::connect(SOCKET).await?;
		if socket.peer_cred()?.uid() != 0 {
			return Err("untrusted Tailscale peer".into());
		}
		request(socket, path).await
	})
	.await?
}

async fn request(socket: UnixStream, path: &str) -> Result<Bytes> {
	let req = Request::get(format!("/localapi/v0/{path}"))
		.header("Host", "local-tailscaled.sock")
		.header("Connection", "close")
		.body(Empty::<Bytes>::new())?;
	let (mut client, connection) = http1::handshake(TokioIo::new(socket)).await?;
	let read = async move {
		let response = client.send_request(req).await?;
		if response.status() != StatusCode::OK {
			return Err(format!("Tailscale LocalAPI: {}", response.status()).into());
		}
		Ok(Limited::new(response.into_body(), 65536).collect().await?.to_bytes())
	};
	let ((), data) = tokio::try_join!(async { connection.await.map_err(crate::BoxError::from) }, read)?;
	Ok(data)
}

#[cfg(test)]
mod tests;
