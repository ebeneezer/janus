// SPDX-License-Identifier: GPL-3.0-or-later
//! A wildcard socket never opts a host into remote browser access.
use std::net::IpAddr;

#[derive(Clone, Copy)]
pub(super) enum Reach {
	Local,
	Lan,
	Tail,
}

impl Reach {
	pub(super) fn allows(self, ip: IpAddr, peer: IpAddr) -> bool {
		match self {
			Self::Local => false,
			Self::Lan => private(ip) && private(peer),
			Self::Tail => tail(ip) && tail(peer),
		}
	}
}

fn private(ip: IpAddr) -> bool {
	match ip {
		IpAddr::V4(a) => a.is_private(),
		IpAddr::V6(a) => a.is_unique_local() && !tail(ip),
	}
}

fn tail(ip: IpAddr) -> bool {
	match ip {
		IpAddr::V4(a) => a.octets()[0] == 100 && (64..128).contains(&a.octets()[1]),
		IpAddr::V6(a) => a.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0],
	}
}

#[test]
fn only_selected_private_interfaces() {
	let ip = |s: &str| s.parse().unwrap();
	let a = ip("192.168.1.10");
	let b = ip("10.10.2.4");
	assert!(!Reach::Local.allows(a, b));
	assert!(!Reach::Tail.allows(a, b));
	assert!(Reach::Lan.allows(a, b));
	assert!(Reach::Lan.allows(ip("fd00::10"), ip("fd00::20")));
	for remote in ["198.51.100.4", "100.77.11.22", "2001:db8::1", "fd7a:115c:a1e0::1"] {
		assert!(!Reach::Lan.allows(a, ip(remote)));
		assert!(!Reach::Lan.allows(ip(remote), b));
	}
}
