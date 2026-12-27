// SPDX-License-Identifier: GPL-3.0-or-later
use crate::janus_catalog::transport::contact::valid;
use std::net::SocketAddr;
use std::{net::ToSocketAddrs, time::Duration};
use tokio::{sync::Semaphore, time::timeout};
async fn resolves(name: &str, local: SocketAddr) -> bool {
	// Keep the permit until the system resolver exits, even after a timeout.
	static LOOKUPS: Semaphore = Semaphore::const_new(16);
	let Ok(permit) = LOOKUPS.try_acquire() else {
		return false;
	};
	let name = name.to_ascii_lowercase();
	let lookup = tokio::task::spawn_blocking(move || {
		let result = (name.as_str(), local.port())
			.to_socket_addrs()
			.is_ok_and(|mut ips| ips.any(|a| a.ip().to_canonical() == local.ip().to_canonical()));
		drop(permit);
		result
	});
	matches!(timeout(Duration::from_secs(3), lookup).await, Ok(Ok(true)))
}

/// Accept DNS only for a reachable listener at the requested address and port.
pub(in super::super) async fn name<'a>(link: super::Link, h: &'a super::HeaderMap) -> Option<&'a str> {
	if !link.allowed() || h.get_all("host").iter().count() != 1 {
		return None;
	}
	let host = h.get("host")?.to_str().ok()?;
	let name = match host.rsplit_once(':') {
		Some((name, p)) if p.parse::<u16>().ok()? == link.local.port() => name,
		None if link.local.port() == 80 => host,
		_ => return None,
	};
	if !valid(name) || name.ends_with('.') || !resolves(name, link.local).await {
		return None;
	}
	Some(name)
}
