// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use axum::body::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;
use tokio::net::TcpStream;
use tokio_rustls::{TlsConnector, rustls::pki_types::ServerName};

#[derive(Clone)]
pub(crate) struct Remote {
	pub address: SocketAddr,
	pub tls: TlsConnector,
}
impl Remote {
	pub(crate) async fn send(&self, request: hyper::http::request::Builder, body: Vec<u8>) -> Result<serde_json::Value> {
		let res = self.stream(request, body).await?;
		if !res.status().is_success() {
			return Err("peer rejected request".into());
		}
		let body = Limited::new(res.into_body(), 4_194_304).collect().await?.to_bytes();
		Ok(serde_json::from_slice(&body)?)
	}
	pub(crate) async fn stream(
		&self,
		request: hyper::http::request::Builder,
		body: Vec<u8>,
	) -> Result<hyper::Response<hyper::body::Incoming>> {
		let stream = TcpStream::connect(self.address).await?;
		let host = ServerName::from(self.address.ip());
		let stream = self.tls.connect(host, stream).await?;
		let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
		tokio::spawn(async move {
			let _ = connection.await;
		});
		let req = request
			.header("Host", self.address.to_string())
			.header("Content-Type", "application/json")
			.header("Connection", "close")
			.body(Full::new(Bytes::from(body)))?;
		Ok(sender.send_request(req).await?)
	}
}
