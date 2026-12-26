// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CURRENT, Instant, Result};
use crate::{janus_catalog::tls, janus_client::file::Identity};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
	sync::OwnedSemaphorePermit,
};
use tokio_rustls::server::TlsStream;
type Socket = TlsStream<TcpStream>;

pub(crate) fn accept(stream: Socket, permit: OwnedSemaphorePermit) {
	tokio::spawn(async move {
		let _ = tokio::time::timeout(super::Duration::from_secs(10), enroll(stream)).await;
		drop(permit);
	});
}
fn check(code: &str, consume: bool) -> Result<()> {
	let mut lock = CURRENT.lock().unwrap();
	let p = lock.as_ref().ok_or("no invitation")?;
	if p.end <= Instant::now() || p.code != code {
		return Err("invalid invitation".into());
	}
	if consume {
		*lock = None;
	}
	Ok(())
}
async fn enroll(mut s: Socket) -> Result<()> {
	let ip = s.get_ref().0.peer_addr()?.ip();
	let n = s.read_u16().await? as usize;
	if n > 8192 {
		return Err("invalid registration".into());
	}
	let mut buf = vec![0; n];
	s.read_exact(&mut buf).await?;
	let (code, cert): (String, String) = serde_json::from_slice(&buf)?;
	check(&code, false)?;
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
	check(&code, true)?;
	crate::janus_host::register(ip, cert).await?;
	proof.write_u8(1).await?;
	proof.shutdown().await?;
	Ok(())
}
