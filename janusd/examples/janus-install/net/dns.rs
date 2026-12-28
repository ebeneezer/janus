// SPDX-License-Identifier: GPL-3.0-or-later
use nix::libc;
use rustix::net::SocketAddrAny;
use std::{
	ffi::CStr,
	net::{IpAddr, SocketAddr, ToSocketAddrs},
	ptr,
	sync::mpsc,
	thread,
	time::Duration,
};
use tokio_rustls::rustls::pki_types::DnsName;

/// Bound the combined reverse and forward lookups, keeping a numeric fallback.
pub(in super::super) fn url(ip: IpAddr) -> String {
	let addr = SocketAddr::new(ip, 8420);
	let (send, recv) = mpsc::channel();
	if thread::Builder::new()
		.spawn(move || {
			let _ = send.send(verified(addr));
		})
		.is_ok()
		&& let Ok(Some(host)) = recv.recv_timeout(Duration::from_secs(2))
	{
		return format!("http://{host}:8420/");
	}
	format!("http://{addr}/")
}

fn verified(addr: SocketAddr) -> Option<String> {
	let socket = SocketAddrAny::from(addr);
	let mut host = [0; 1025];
	// SAFETY: rustix provides the native sockaddr and its matching length.
	// getnameinfo writes at most host.len() bytes including the terminating NUL.
	let status = unsafe {
		libc::getnameinfo(
			socket.as_ptr().cast(),
			socket.addr_len(),
			host.as_mut_ptr(),
			host.len() as libc::socklen_t,
			ptr::null_mut(),
			0,
			libc::NI_NAMEREQD,
		)
	};
	if status != 0 {
		return None;
	}
	// SAFETY: a successful getnameinfo terminated the supplied buffer.
	let raw = unsafe { CStr::from_ptr(host.as_ptr()) }.to_str().ok()?;
	let name = raw.strip_suffix('.').unwrap_or(raw).to_ascii_lowercase();
	if !name.contains('.') || DnsName::try_from(name.as_str()).is_err() {
		return None;
	}
	(name.as_str(), addr.port())
		.to_socket_addrs()
		.ok()?
		.any(|a| a.ip().to_canonical() == addr.ip())
		.then_some(name)
}
