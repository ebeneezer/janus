// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use axum::body::Body;

use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use std::net::SocketAddr;

use tokio_rustls::{TlsConnector, rustls::pki_types::ServerName};

#[derive(Clone)]
pub(crate) struct Remote {
	pub address: SocketAddr,
	pub tls: TlsConnector,
}
impl Remote {
	pub(crate) async fn send(&self, request: hyper::http::request::Builder, body: Vec<u8>) -> Result<serde_json::Value> {
		let res = self.stream(request, body).await?;
		super::dial::decode(res).await
	}
	pub(crate) async fn stream(
		&self,
		request: hyper::http::request::Builder,
		body: Vec<u8>,
	) -> Result<hyper::Response<hyper::body::Incoming>> {
		self
			.exchange(request.header("Content-Type", "application/json"), Body::from(body))
			.await
	}
	pub(crate) async fn exchange(
		&self,
		request: hyper::http::request::Builder,
		body: Body,
	) -> Result<hyper::Response<hyper::body::Incoming>> {
		self.dispatch(request.body(body)?).await
	}
	/// Send a prepared request, preserving informational response handlers.
	pub(crate) async fn dispatch(
		&self,
		mut req: hyper::Request<Body>,
	) -> Result<hyper::Response<hyper::body::Incoming>> {
		let (stream, t) = super::dial::connect(self.address).await?;
		let host = ServerName::from(self.address.ip());
		let stream = self.tls.connect(host, stream).await?;
		let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
		tokio::spawn(async move {
			let _ = connection.await;
		});
		req.headers_mut().insert("Host", self.address.to_string().parse()?);
		req.headers_mut().insert("Connection", "close".parse()?);
		let ping = matches!(req.uri().path(), "/api/server" | "/api/hive/metrics");
		let mut response = sender.send_request(req).await?;
		if ping {
			response.extensions_mut().insert(t);
		}
		Ok(response)
	}
}
