// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) trait Channel: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Channel for T {}
pub(super) type Pipe = Box<dyn Channel>;

pub(super) async fn write(s: &mut Pipe, v: &impl Serialize) -> Result<()> {
	let raw = serde_json::to_vec(v)?;
	s.write_u16(raw.len().try_into()?).await?;
	s.write_all(&raw).await?;
	s.flush().await?;
	Ok(())
}
pub(super) async fn read<T: serde::de::DeserializeOwned>(s: &mut Pipe, limit: usize) -> Result<T> {
	let n = usize::from(s.read_u16().await?);
	if n > limit {
		return Err("invalid registration length".into());
	}
	let mut bytes = vec![0; n];
	s.read_exact(&mut bytes).await?;
	Ok(serde_json::from_slice(&bytes)?)
}

/// Each server proves its own outbound pin and checks the other's listener.
pub(super) async fn accept(s: Pipe, peer: &Card) -> Result<Pipe> {
	peer.validate()?;
	let cert = tls::decode(peer.certificate.as_bytes())?;
	let pins = Identity::from([("candidate".into(), peer.certificate.clone())]);
	let socket = tls::server(&pins, false)?.accept(s).await?;
	if socket.get_ref().1.peer_certificates().and_then(|v| v.first()) != cert.first() {
		return Err("identity mismatch".into());
	}
	Ok(Box::new(socket))
}
pub(super) async fn connect(s: Pipe, own: &Card, ca: &str, address: SocketAddr) -> Result<Pipe> {
	let link = connector(own, ca)?;
	Ok(Box::new(link.connect(address.ip().into(), s).await?))
}
pub(super) fn connector(own: &Card, ca: &str) -> Result<tokio_rustls::TlsConnector> {
	tls::connect(
		&Identity::from([
			("ca.pem".into(), ca.into()),
			("cert.pem".into(), own.certificate.clone()),
			("key.pem".into(), String::from_utf8(secret::read("key.pem")?)?),
		]),
		true,
	)
}
