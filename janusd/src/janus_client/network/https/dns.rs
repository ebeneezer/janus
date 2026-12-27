// SPDX-License-Identifier: GPL-3.0-or-later
//! Never resolve arbitrary peer input. Scope each TLS connection to its own destination.
use super::{Endpoint, SocketAddr};
use crate::janus_catalog::transport::contact::valid;
use std::{net::ToSocketAddrs, time::Duration};
use tokio::{sync::Semaphore, time::timeout};

impl Endpoint {
	pub(in super::super) async fn accepts(&self, name: &str, local: SocketAddr) -> bool {
		if name.eq_ignore_ascii_case("localhost") {
			return local.ip().to_canonical().is_loopback() && self.covers(name);
		}
		if !valid(name) || name.ends_with('.') || !self.covers(name) {
			return false;
		}
		resolves(name, local).await
	}
}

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
