// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, Instant, Sessions};
use std::{
	io::Read,
	os::{
		linux::net::SocketAddrExt,
		unix::{
			fs::MetadataExt,
			net::{SocketAddr, UnixListener, UnixStream},
		},
	},
	time::Duration,
};

fn address(port: u16) -> std::io::Result<SocketAddr> {
	SocketAddr::from_abstract_name(format!("janusd-web-{port}"))
}

/// Print a one-use code directly to the operator's terminal or SSH pipe.
pub(crate) fn code() -> Result<(), BoxError> {
	let mut args = std::env::args().skip(2);
	let port = args.next().as_deref().unwrap_or("8420").parse()?;
	if args.next().is_some() {
		return Err("usage: janusd --web-code [PORT]".into());
	}
	let mut socket = UnixStream::connect_addr(&address(port)?)?;
	socket.set_read_timeout(Some(Duration::from_secs(3)))?;
	let mut token = [0; 32];
	socket
		.read_exact(&mut token)
		.map_err(|_| "Run as the local client service user or root")?;
	if !token.iter().all(u8::is_ascii_hexdigit) {
		return Err("Invalid web code".into());
	}
	println!("{}", std::str::from_utf8(&token)?);
	Ok(())
}

pub(super) fn listen(auth: Sessions, port: u16) -> Result<(), BoxError> {
	let socket = UnixListener::bind_addr(&address(port)?)?;
	socket.set_nonblocking(true)?;
	let socket = tokio::net::UnixListener::from_std(socket)?;
	let owner = std::fs::metadata("/proc/self")?.uid();
	tokio::spawn(async move {
		while let Ok((stream, _)) = socket.accept().await {
			if stream.writable().await.is_err() {
				continue;
			}
			if let Ok(peer) = stream.peer_cred()
				&& (peer.uid() == 0 || peer.uid() == owner)
				&& let Ok(code) = super::super::change::revision()
				&& let Ok(mut ticket) = auth.ticket.lock()
			{
				*ticket = Some((Instant::now(), code.clone()));
				let _ = stream.try_write(code.as_bytes());
			}
		}
	});
	Ok(())
}
