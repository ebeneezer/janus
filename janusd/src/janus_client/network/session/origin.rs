// SPDX-License-Identifier: GPL-3.0-or-later
use axum::http::{HeaderMap, Method};
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy)]
pub(in super::super) struct Link {
	pub local: SocketAddr,
	pub peer: IpAddr,
	pub reach: super::super::Reach,
}

pub(super) mod entry;

impl Link {
	pub(in super::super) fn allowed(self) -> bool {
		let ip = self.local.ip().to_canonical();
		ip == self.peer || ip.is_loopback() && self.peer.is_loopback() || self.reach.allows(ip, self.peer)
	}
	pub(super) fn scope(self, h: &HeaderMap, m: &Method, page: bool, name: Option<&str>) -> Option<String> {
		let ip = self.local.ip().to_canonical();
		let local = ip == self.peer || (ip.is_loopback() && self.peer.is_loopback());
		if !self.allowed() {
			return None;
		}
		let host = h.get("host")?.to_str().ok()?;
		let addr = SocketAddr::new(ip, self.local.port());
		let named = name.is_some_and(|v| host == format!("{v}:{}", addr.port()) || addr.port() == 443 && v == host);
		let exact = named || name.is_none() && (host == addr.to_string() || addr.port() == 443 && host == ip.to_string());
		let tunnel = host.parse::<SocketAddr>().is_ok_and(|a| a.ip().is_loopback())
			|| host
				.strip_prefix("localhost:")
				.is_some_and(|v| v.parse::<u16>().is_ok());
		if !(exact || local && tunnel && name.is_none_or(|s| s == "localhost")) || h.get_all("host").iter().count() != 1 {
			return None;
		}
		let mut origins = h.get_all("origin").iter();
		if let Some(origin) = origins.next() {
			if origin != &format!("https://{host}") || origins.next().is_some() {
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
