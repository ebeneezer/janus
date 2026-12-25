// SPDX-License-Identifier: GPL-3.0-or-later
//! Bind the actual interface addresses as well as the Darwin interface index.
use super::{SocketAddr, TcpListener, bind};
use nix::{ifaddrs::getifaddrs, net::if_::if_nametoindex};
use std::{collections::BTreeSet, io, num::NonZeroU32};

pub(super) fn names() -> Result<BTreeSet<String>, &'static str> {
	Ok(getifaddrs()
		.map_err(|_| "Cannot read network interfaces.")?
		.map(|a| a.interface_name)
		.collect())
}

pub(super) fn pin(socket: &tokio::net::TcpSocket, name: &str, addr: SocketAddr) -> io::Result<()> {
	let index = NonZeroU32::new(if_nametoindex(name)?).ok_or(io::ErrorKind::NotFound)?;
	let s = socket2::SockRef::from(socket);
	if addr.is_ipv4() {
		s.bind_device_by_index_v4(Some(index))
	} else {
		s.bind_device_by_index_v6(Some(index))
	}
}

pub(super) fn listeners(mut port: u16, names: &[String]) -> io::Result<Vec<TcpListener>> {
	let mut sockets = Vec::new();
	for name in names {
		let addresses: BTreeSet<_> = getifaddrs()?
			.filter(|a| a.interface_name == *name)
			.filter_map(|a| {
				let local = a.flags.contains(nix::net::if_::InterfaceFlags::IFF_LOOPBACK);
				let s = a.address?;
				s.as_sockaddr_in()
					.copied()
					.map(SocketAddr::from)
					.or_else(|| s.as_sockaddr_in6().copied().map(SocketAddr::from))
					.filter(|addr| !local || addr.ip().is_loopback())
			})
			.filter(|a| !a.ip().is_unspecified() && !a.ip().is_multicast())
			.collect();
		if addresses.is_empty() {
			return Err(io::ErrorKind::AddrNotAvailable.into());
		}
		for mut addr in addresses {
			addr.set_port(port);
			let listener = bind::one(addr, Some(name))?;
			port = listener.local_addr()?.port();
			sockets.push(listener);
		}
	}
	Ok(sockets)
}
