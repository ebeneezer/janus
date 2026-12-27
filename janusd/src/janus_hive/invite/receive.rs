// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, pending};
use crate::{janus_catalog::tls, janus_client::file::Identity};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
	sync::OwnedSemaphorePermit,
};
use tokio_rustls::server::TlsStream;
type Socket = TlsStream<TcpStream>;

pub(crate) fn accept(stream: Socket, vacant: bool, permit: OwnedSemaphorePermit) {
	tokio::spawn(async move {
		let _ = tokio::time::timeout(super::Duration::from_secs(18), enroll(stream, vacant)).await;
		drop(permit);
	});
}
async fn enroll(mut s: Socket, vacant: bool) -> Result<()> {
	let ip = s.get_ref().0.peer_addr()?.ip();
	let n = s.read_u16().await? as usize;
	if vacant && n == usize::from(u16::from_be_bytes(*b"GE")) {
		return super::web::serve(s).await;
	}
	if vacant && n == usize::from(u16::from_be_bytes(*b"SR")) {
		return crate::janus_host::pairing::receive(s).await;
	}
	if n > 8192 {
		return Err("invalid registration".into());
	}
	let mut buf = vec![0; n];
	s.read_exact(&mut buf).await?;
	let (code, cert): (String, String) = serde_json::from_slice(&buf)?;
	pending::check(&code, false)?;
	let expected = tls::decode(cert.as_bytes())?;
	if expected.len() != 1 {
		return Err("invalid certificate".into());
	}
	// Require a TLS CertificateVerify for this exact candidate before storing membership.
	let pins = Identity::from([("candidate".into(), cert.clone())]);
	let mut proof = tls::server(&pins, false)?.accept(s).await?;
	if proof.get_ref().1.peer_certificates().and_then(|c| c.first()) != expected.first() {
		return Err("identity mismatch".into());
	}

	crate::janus_host::register(ip, cert, &code).await?;
	proof.write_u8(1).await?;
	proof.shutdown().await?;
	Ok(())
}
