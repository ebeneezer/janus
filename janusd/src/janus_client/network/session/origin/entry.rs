// SPDX-License-Identifier: GPL-3.0-or-later
//! Only navigation to the public document can arrive from a different site.
use super::{HeaderMap, Link, Method, SocketAddr, tail};
use crate::janus_catalog::transport::contact::valid;
use tokio::{
	net::lookup_host,
	time::{Duration, timeout},
};

pub(in super::super) fn page(h: &HeaderMap, method: &Method, path: &str) -> bool {
	matches!(*method, Method::GET | Method::HEAD)
		&& matches!(path, "/" | "/index.html")
		&& !h.contains_key("origin")
		&& h.get("sec-fetch-mode").is_none_or(|v| v == "navigate")
		&& h.get("sec-fetch-dest").is_none_or(|v| v == "document")
		&& (!h.contains_key("sec-fetch-site") || h.contains_key("sec-fetch-mode") && h.contains_key("sec-fetch-dest"))
}

impl Link {
	fn alias(self, h: &HeaderMap) -> Option<&str> {
		if !self.tailnet
			|| !tail(self.local.ip().to_canonical())
			|| !tail(self.peer)
			|| h.get_all("host").iter().count() != 1
		{
			return None;
		}
		let value = h.get("host")?.to_str().ok()?;
		let name = match value.rsplit_once(':') {
			Some((name, port)) if port == self.local.port().to_string() => name,
			None if self.local.port() == 80 => value,
			_ => return None,
		};
		valid(name).then_some(name.trim_end_matches('.'))
	}

	pub(in super::super) async fn target(self, h: &HeaderMap) -> Option<SocketAddr> {
		let lookup = lookup_host((self.alias(h)?, self.local.port()));
		let mut addrs = timeout(Duration::from_secs(3), lookup).await.ok()?.ok()?;
		let local = SocketAddr::new(self.local.ip().to_canonical(), self.local.port());
		addrs.any(|addr| addr == local).then_some(local)
	}
}
#[cfg(test)]
mod tests;
