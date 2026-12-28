// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Address, IpAddr, Result};
use nix::libc;
use std::{ffi::CStr, ptr};

struct Inventory(*mut libc::ifaddrs);
impl Drop for Inventory {
	fn drop(&mut self) {
		// SAFETY: only a successful getifaddrs constructs this owner.
		unsafe { libc::freeifaddrs(self.0) }
	}
}

/// Snapshot active IP addresses, excluding IPv6 addresses that require a scope ID.
pub(super) fn read() -> Result<Vec<Address>> {
	let mut head = ptr::null_mut();
	// SAFETY: libc fills head on success. Inventory owns the nodes and their
	// strings and family-specific sockaddr values until all data has been copied.
	unsafe {
		if libc::getifaddrs(&mut head) != 0 {
			return Err(std::io::Error::last_os_error().into());
		}
		let inventory = Inventory(head);
		let mut next = inventory.0;
		let mut rows = Vec::new();
		while let Some(node) = next.as_ref() {
			next = node.ifa_next;
			let addr = node.ifa_addr;
			if addr.is_null() || node.ifa_flags & libc::IFF_UP as u32 == 0 {
				continue;
			}
			let ip = match i32::from((*addr).sa_family) {
				libc::AF_INET => IpAddr::from((*addr.cast::<libc::sockaddr_in>()).sin_addr.s_addr.to_ne_bytes()),
				libc::AF_INET6 => IpAddr::from((*addr.cast::<libc::sockaddr_in6>()).sin6_addr.s6_addr),
				_ => continue,
			};
			if ip.is_multicast() || ip.is_unspecified() || matches!(ip, IpAddr::V6(v) if v.is_unicast_link_local()) {
				continue;
			}
			let Ok(name) = CStr::from_ptr(node.ifa_name).to_str() else {
				continue;
			};
			if !name.contains([',', ':']) && !name.chars().any(char::is_control) {
				rows.push((name.to_owned(), ip));
			}
		}
		rows.sort();
		rows.dedup();
		Ok(rows)
	}
}
