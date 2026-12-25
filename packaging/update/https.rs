// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use axum::body::Body;
use hyper::{Request, Response, body::Incoming, client::conn::http1};
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;
use tokio_rustls::{
	TlsConnector,
	rustls::{ClientConfig, RootCertStore},
};

pub(super) async fn get(host: &'static str, path: &str, head: bool) -> Result<Response<Incoming>> {
	#[cfg(not(target_os = "android"))]
	let bundle = std::fs::read("/etc/ssl/certs/ca-certificates.crt")?;
	let mut roots = RootCertStore::empty();
	#[cfg(target_os = "android")]
	roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
	#[cfg(not(target_os = "android"))]
	roots.add_parsable_certificates(crate::janus_catalog::tls::decode(&bundle)?);
	let config = ClientConfig::builder_with_provider(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider().into())
		.with_safe_default_protocol_versions()?
		.with_root_certificates(roots)
		.with_no_client_auth();
	let stream = TcpStream::connect((host, 443)).await?;
	let socket = TlsConnector::from(std::sync::Arc::new(config))
		.connect(host.try_into()?, stream)
		.await?;
	let (mut sender, conn) = http1::handshake(TokioIo::new(socket)).await?;
	tokio::spawn(async move {
		let _ = conn.await;
	});
	let req = Request::builder()
		.uri(path)
		.method(if head { "HEAD" } else { "GET" })
		.header("Host", host)
		.header("Connection", "close")
		.header("Cache-Control", "no-cache")
		.header("User-Agent", "janusd-updater")
		.body(Body::empty())?;
	Ok(sender.send_request(req).await?)
}
pub(super) fn redirect(r: &Response<Incoming>) -> Result<&str> {
	if !r.status().is_redirection() {
		return Err("expected GitHub redirect".into());
	}
	Ok(r.headers().get("location").ok_or("no redirect")?.to_str()?)
}
