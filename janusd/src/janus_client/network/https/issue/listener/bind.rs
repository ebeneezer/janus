// SPDX-License-Identifier: GPL-3.0-or-later
use super::TcpListener;
use std::io::{ErrorKind, Result};
use tokio::net::TcpSocket;

/// Prefer a single dual-stack socket. Do not mask an occupied or restricted port.
pub(super) async fn port80() -> Result<TcpListener> {
	match dual() {
		Err(e)
			if e.kind() == ErrorKind::AddrNotAvailable
				|| e.raw_os_error() == Some(nix::errno::Errno::EAFNOSUPPORT as i32) =>
		{
			TcpListener::bind("0.0.0.0:80").await
		}
		result => result,
	}
}

fn dual() -> Result<TcpListener> {
	let socket = TcpSocket::new_v6()?;
	socket.set_reuseaddr(true)?;
	rustix::net::sockopt::set_ipv6_v6only(&socket, false)?;
	socket.bind(([0u16; 8], 80).into())?;
	socket.listen(64)
}
