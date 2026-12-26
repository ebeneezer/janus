// SPDX-License-Identifier: GPL-3.0-or-later
use axum::http::{HeaderMap, Method};
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy)]
pub(in super::super) struct Link {
	pub local: SocketAddr,
	pub peer: IpAddr,
	pub tailnet: bool,
}

pub(super) mod entry;

impl Link {
	pub(super) fn scope(self, h: &HeaderMap, m: &Method, page: bool) -> Option<String> {
		let ip = self.local.ip().to_canonical();
		let local = ip == self.peer || (ip.is_loopback() && self.peer.is_loopback());
		if !(local || self.tailnet && tail(ip) && tail(self.peer)) {
			return None;
		}
		let host = h.get("host")?.to_str().ok()?;
		let addr = SocketAddr::new(ip, self.local.port());
		let exact = host == addr.to_string() || addr.port() == 80 && host == ip.to_string();
		let tunnel = host.parse::<SocketAddr>().is_ok_and(|a| a.ip().is_loopback())
			|| host
				.strip_prefix("localhost:")
				.is_some_and(|v| v.parse::<u16>().is_ok());
		if !(exact || local && tunnel) || h.get_all("host").iter().count() != 1 {
			return None;
		}
		let mut origins = h.get_all("origin").iter();
		if let Some(origin) = origins.next() {
			if origin != &format!("http://{host}") || origins.next().is_some() {
				return None;
			}
		} else if !matches!(*m, Method::GET | Method::HEAD) {
			return None;
		}
		if !page
			&& h
				.get("sec-fetch-site")
				.is_some_and(|v| v != "same-origin" && v != "none")
		{
			return None;
		}
		Some(format!("{host}|{addr}|{}", self.peer))
	}
}

fn tail(ip: IpAddr) -> bool {
	match ip {
		IpAddr::V4(a) => a.octets()[0] == 100 && (64..128).contains(&a.octets()[1]),
		IpAddr::V6(a) => a.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
	}
}
