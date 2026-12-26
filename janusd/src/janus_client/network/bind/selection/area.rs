// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::Reach;
use std::net::SocketAddr;

pub(in super::super) fn select(addr: SocketAddr, nic: Option<&str>) -> Reach {
	match nic {
		Some("lo") => Reach::Local,
		Some("tailscale0") => Reach::Tail,
		None if addr.ip().is_unspecified() => Reach::Local,
		_ => Reach::Lan,
	}
}
