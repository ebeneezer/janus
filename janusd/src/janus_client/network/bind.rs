// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, SocketAddr, TcpListener};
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

pub(super) fn one(addr: SocketAddr, nic: Option<&str>) -> std::io::Result<TcpListener> {
	let socket = if addr.is_ipv4() {
		TcpSocket::new_v4()?
	} else {
		let s = TcpSocket::new_v6()?;
		rustix::net::sockopt::set_ipv6_v6only(&s, cfg!(target_os = "macos") && nic.is_some())?;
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
		#[cfg(target_os = "macos")]
		super::darwin::pin(&socket, name, addr)?;
		#[cfg(not(any(target_os = "linux", target_os = "macos")))]
		return Err(std::io::Error::other(format!("Cannot bind interface {name}")));
	}
	socket.bind(addr)?;
	socket.listen(128)
}

pub(super) fn devices(port: u16, names: &[String]) -> std::io::Result<Vec<TcpListener>> {
	let mut addr = SocketAddr::from(([0; 8], port));
	if TcpSocket::new_v6().is_err() {
		addr = SocketAddr::from(([0; 4], port));
	}
	if names.is_empty() {
		return Ok(vec![one(addr, None)?]);
	}
	#[cfg(target_os = "macos")]
	{
		super::darwin::listeners(port, names)
	}
	#[cfg(not(target_os = "macos"))]
	names.iter().map(|n| one(addr, Some(n))).collect()
}
