// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CURRENT, Instant, Result};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};
use tokio_rustls::server::TlsStream;
type Socket = TlsStream<TcpStream>;

pub(crate) fn accept(stream: Socket) {
	tokio::spawn(async move {
		let _ = tokio::time::timeout(super::Duration::from_secs(10), enroll(stream)).await;
	});
}
async fn enroll(mut socket: Socket) -> Result<()> {
	let ip = socket.get_ref().0.peer_addr()?.ip();
	let n = socket.read_u16().await? as usize;
	if n > 8192 {
		return Err("invalid registration".into());
	}
	let mut buf = vec![0; n];
	socket.read_exact(&mut buf).await?;
	let (code, cert): (String, String) = serde_json::from_slice(&buf)?;
	{
		let mut lock = CURRENT.lock().unwrap();
		let p = lock.as_ref().ok_or("no invitation")?;
		if p.end <= Instant::now() || p.code != code {
			return Err("invalid invitation".into());
		}
		*lock = None;
	}
	crate::janus_host::register(ip, cert).await?;
	socket.write_u8(1).await?;
	socket.shutdown().await?;
	Ok(())
}
