// SPDX-License-Identifier: GPL-3.0-or-later
//! Derive the HTTPS name from the local configuration, never the incoming SNI.
use super::*;
mod candidates;
use candidates::lineage;
#[cfg(test)]
mod tests;

pub(in super::super) fn detect(addr: SocketAddr, bind: Option<&str>) -> Option<Source> {
	let system = fs::read_to_string("/proc/sys/kernel/hostname").ok()?;
	let hosts = fs::read_to_string("/etc/hosts").unwrap_or_default();
	let name = bind
		.and_then(|s| s.rsplit_once(':'))
		.map(|(host, _)| host.trim_end_matches('.').to_ascii_lowercase())
		.filter(|host| crate::janus_catalog::transport::contact::valid(host))
		.or_else(|| machine(&system, &hosts, addr))?;
	lineage(Path::new("/etc/letsencrypt/live"), name)
}

fn machine(system: &str, hosts: &str, addr: SocketAddr) -> Option<String> {
	use crate::janus_catalog::transport::contact::valid;
	let short = system.trim().to_ascii_lowercase();
	if valid(&short) {
		return Some(short);
	}
	if short.is_empty() {
		return None;
	}
	let mut found = None;
	for row in hosts.lines() {
		let mut fields = row.split('#').next()?.split_ascii_whitespace();
		let Some(ip) = fields.next().and_then(|s| s.parse::<std::net::IpAddr>().ok()) else {
			continue;
		};
		if ip != addr.ip() && !ip.is_loopback() {
			continue;
		}
		for field in fields {
			let fqdn = field.to_ascii_lowercase();
			if fqdn.split('.').next() != Some(&short) || !valid(&fqdn) {
				continue;
			}
			if found.as_ref().is_some_and(|s| s != &fqdn) {
				return None;
			}
			found = Some(fqdn)
		}
	}
	found
}
