// SPDX-License-Identifier: GPL-3.0-or-later
use super::SocketAddr;
use std::{
	collections::BTreeSet,
	fs,
	net::{IpAddr, Ipv6Addr},
};

pub(super) fn list(addr: SocketAddr) -> Vec<String> {
	let ip = addr.ip().to_canonical();
	let mut names = BTreeSet::from(["127.0.0.1".to_string(), "::1".into(), "localhost".into()]);
	if !ip.is_unspecified() {
		names.insert(ip.to_string());
	} else {
		// The sandbox permits Internet sockets but no netlink socket.
		let table = fs::read_to_string("/proc/net/fib_trie").unwrap_or_default();
		for (row, kind) in table.lines().zip(table.lines().skip(1)) {
			if kind.trim() == "/32 host LOCAL"
				&& let Some(ip) = row.split_whitespace().last().and_then(|s| s.parse::<IpAddr>().ok())
				&& allowed(ip)
			{
				names.insert(ip.to_string());
			}
		}
		let table = fs::read_to_string("/proc/net/if_inet6").unwrap_or_default();
		for s in table.lines().filter_map(|s| s.split_whitespace().next()) {
			if let Ok(n) = u128::from_str_radix(s, 16) {
				let a = Ipv6Addr::from(n);
				if a.is_unique_local() {
					names.insert(a.to_string());
				}
			}
		}
	}
	let first = if ip.is_unspecified() {
		"127.0.0.1".into()
	} else {
		ip.to_string()
	};
	names.remove(&first);
	std::iter::once(first).chain(names).take(64).collect()
}
fn allowed(ip: IpAddr) -> bool {
	matches!(ip,IpAddr::V4(a) if a.is_private() || matches!(a.octets(),[100,64..=127,_,_]))
}
