// SPDX-License-Identifier: GPL-3.0-or-later
//! Installer traffic stays on the existing OS credential checked socket.
use super::super::https;
use super::{BoxError, Instant, Sessions, setup};
use crate::janus_hive::{Hub, admit};
use std::{
	os::{
		linux::net::SocketAddrExt,
		unix::{
			fs::MetadataExt,
			net::{SocketAddr, UnixListener},
		},
	},
	time::Duration,
};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::UnixStream,
	time::timeout,
};
mod client;
pub(crate) use client::command;
mod local;

fn address(port: u16) -> std::io::Result<SocketAddr> {
	SocketAddr::from_abstract_name(format!("janusd-web-{port}"))
}
pub(super) fn listen(auth: Sessions, port: u16, h: Hub, certs: https::Live) -> Result<(), BoxError> {
	let socket = UnixListener::bind_addr(&address(port)?)?;
	socket.set_nonblocking(true)?;
	let socket = tokio::net::UnixListener::from_std(socket)?;
	let owner = std::fs::metadata("/proc/self")?.uid();
	tokio::spawn(async move {
		while let Ok((stream, _)) = socket.accept().await {
			let Ok(peer) = stream.peer_cred() else { continue };
			if ![0, owner].contains(&peer.uid()) {
				continue;
			}
			let Some(tls) = certs.borrow().clone() else { continue };
			if time::OffsetDateTime::now_utc().unix_timestamp() >= tls.until {
				continue;
			}
			let job = local::handle(stream, auth.clone(), h.clone(), tls, port, certs.clone());
			let _ = timeout(Duration::from_secs(10), job).await;
		}
	});
	Ok(())
}
