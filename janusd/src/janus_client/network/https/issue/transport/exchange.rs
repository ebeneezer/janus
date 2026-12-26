// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use hyper::{client::conn::http1, header::HOST};
use hyper_util::rt::TokioIo;
use tokio::{net::TcpStream, time::timeout};

/// Verify the destination before sending any bytes, and never follow redirects.
pub(in super::super) async fn send(
	tls: TlsConnector,
	mut req: Request<BodyWrapper<Bytes>>,
) -> Result<Response<Full<Bytes>>> {
	timeout(Duration::from_secs(25), async {
		let uri = req.uri();
		let dest = uri.authority().ok_or("no HTTPS authority")?;
		if uri.scheme_str() != Some("https") || dest.as_str().contains('@') {
			return Err("invalid HTTPS URL".into());
		}
		let host = dest.host().trim_matches(['[', ']']);
		let addr = (host, dest.port_u16().unwrap_or(443));
		let stream = tls
			.connect(host.to_owned().try_into()?, TcpStream::connect(addr).await?)
			.await?;
		let (mut sender, conn) = http1::handshake(TokioIo::new(stream)).await?;
		let path = uri.path_and_query().ok_or("missing path")?.as_str().parse()?;
		let header = dest.as_str().parse()?;
		req.headers_mut().insert(HOST, header);
		*req.uri_mut() = path;
		let read = async {
			let (parts, body) = sender.send_request(req).await?.into_parts();
			let body = Limited::new(body, 262144).collect().await?.to_bytes();
			Ok(Response::from_parts(parts, Full::new(body)))
		};
		tokio::pin!(read);
		tokio::select! {
			out = &mut read => out,
			closed = conn => { closed?; read.await }
		}
	})
	.await?
}

impl Transport {
	/// Read a bounded successful DNS provider response only.
	pub(in super::super) async fn json(&self, req: Request<BodyWrapper<Bytes>>) -> Result<serde_json::Value> {
		let response = send(self.0.clone(), req).await?;
		if !response.status().is_success() {
			return Err("DNS provider request rejected".into());
		}
		let data = response.into_body().collect().await?.to_bytes();
		Ok(serde_json::from_slice(&data)?)
	}
}
