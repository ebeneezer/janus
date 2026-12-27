// SPDX-License-Identifier: GPL-3.0-or-later
//! A separate one-request service. No route to the authenticated API.
use super::Result;
use axum::{body::Body, response::Response};
use hyper::{Method, Request, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use tokio::{
	io::{self, AsyncReadExt},
	net::TcpStream,
};
use tokio_rustls::server::TlsStream;
pub(super) mod view;

pub(super) async fn serve(s: TlsStream<TcpStream>) -> Result<()> {
	let local = s.get_ref().0.local_addr()?;
	let (read, write) = io::split(s);
	let io = io::join(b"GE".as_slice().chain(read), write);
	http1::Builder::new()
		.keep_alive(false)
		.max_buf_size(16384)
		.serve_connection(TokioIo::new(io), service_fn(move |req| get(local, req)))
		.await?;
	Ok(())
}

async fn get(local: std::net::SocketAddr, req: Request<hyper::body::Incoming>) -> Result<Response> {
	let html = if req.method() == Method::GET
		&& req.uri() == "/"
		&& !req.headers().contains_key("transfer-encoding")
		&& !req.headers().contains_key("content-length")
	{
		crate::janus_host::member::page(local).await.ok()
	} else {
		None
	};
	let response = Response::builder()
		.status(if html.is_some() { 200 } else { 404 })
		.header("content-type", "text/html; charset=utf-8")
		.header("cache-control", "no-store")
		.header("referrer-policy", "no-referrer")
		.header("x-content-type-options", "nosniff")
		.header("cross-origin-resource-policy", "same-origin")
		.header(
			"content-security-policy",
			"default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
		)
		.body(Body::from(html.unwrap_or_default()))?;
	Ok(response)
}
