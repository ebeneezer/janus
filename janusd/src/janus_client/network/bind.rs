// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, Reach, SocketAddr, TcpListener};
pub(super) type Listener = (TcpListener, Reach);
use tokio::net::TcpSocket;

pub(super) async fn tailscale(addr: Option<SocketAddr>) -> Result<(), BoxError> {
	let ip = tokio::process::Command::new("tailscale")
		.args(["ip", "-4"])
		.output()
		.await?;
	if !ip.status.success()
		|| addr.ok_or("missing Tailscale binding")?.ip().to_string() != std::str::from_utf8(&ip.stdout)?.trim()
	{
		return Err("Tailscale address mismatch".into());
	}
	Ok(())
}

pub(super) fn one(addr: SocketAddr, nic: Option<&str>) -> std::io::Result<Listener> {
	let socket = if addr.is_ipv4() {
		TcpSocket::new_v4()?
	} else {
		let s = TcpSocket::new_v6()?;
		rustix::net::sockopt::set_ipv6_v6only(&s, false)?;
		s
	};
	socket.set_reuseaddr(true)?;
	// Allow same-user overlap while the old listener drains.
	socket.set_reuseport(true)?;
	if let Some(name) = nic {
		if name.is_empty() || name.len() > 15 || name.as_bytes().contains(&0) {
			return Err(std::io::Error::other("invalid interface"));
		}
		#[cfg(target_os = "linux")]
		socket.bind_device(Some(name.as_bytes()))?;
		#[cfg(not(target_os = "linux"))]
		return Err(std::io::Error::other(format!("Cannot bind interface {name}")));
	}
	socket.bind(addr)?;
	Ok((socket.listen(128)?, selection::area::select(addr, nic)))
}

mod selection;
pub(super) use selection::{devices, listeners};
pub(super) async fn address(bind: Option<&str>) -> Result<Option<SocketAddr>, BoxError> {
	match bind {
		Some(s) => Ok(Some(tokio::net::lookup_host(s).await?.next().ok_or("invalid bind")?)),
		None => Ok(None),
	}
}
