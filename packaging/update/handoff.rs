// SPDX-License-Identifier: GPL-3.0-or-later
//! Hand over only the signed native package. Hold the job gate through restart.
use super::{Result, SOCKET, github};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::UnixStream,
};
pub(super) async fn send(n: u64, tag: Option<&str>) -> Result<()> {
	if tag.is_some() && crate::janus_activity::try_update().is_none() {
		tracing::info!("deferring update during active jobs");
		return Ok(());
	}
	let mut s = UnixStream::connect(SOCKET).await?;
	if s.peer_cred()?.uid() != 0 {
		return Err("untrusted installer".into());
	}
	s.write_u64(n).await?;
	match s.read_u8().await? {
		0 => return Ok(()),
		1 => {}
		_ => return Err("unexpected installer response".into()),
	}
	let tag = tag.ok_or("inconsistent release versions")?;
	let bytes = tokio::time::timeout(std::time::Duration::from_secs(45), github::download(tag)).await??;
	s.write_u32(bytes.len().try_into()?).await?;
	s.write_all(&bytes).await?;
	if s.read_u8().await? != 2 {
		return Err("installer declined package".into());
	}
	let Some(guard) = crate::janus_activity::try_update() else {
		tracing::info!("deferring activation during active jobs");
		return Ok(());
	};
	tracing::info!(tag, "ready for signed update");
	s.write_u8(3).await?;
	let result = s.read_u8().await;
	drop(guard);
	result?;
	Err("activation did not restart this daemon".into())
}
