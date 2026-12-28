// SPDX-License-Identifier: GPL-3.0-or-later
use super::{IpAddr, Result};
use std::net::{Ipv6Addr, SocketAddr};
use toml_edit::{Array, DocumentMut, table, value};

pub(super) fn valid(target: &str) -> bool {
	let Some((host, port)) = target.rsplit_once(':') else {
		return false;
	};
	if !port.parse::<u16>().is_ok_and(|p| p > 0 && p.to_string() == port)
		|| host.is_empty()
		|| host.len() > 1024
		|| host.contains([',', '@'])
		|| host.chars().any(char::is_control)
	{
		return false;
	}
	if host.starts_with('/') {
		return host.len() > 1 && !host.contains(':');
	}
	host
		.strip_prefix('[')
		.and_then(|v| v.strip_suffix(']'))
		.is_some_and(|ip| ip.parse::<Ipv6Addr>().is_ok())
		|| host.bytes().all(|v| v.is_ascii_alphanumeric() || b"-_.".contains(&v))
}

pub(super) fn render(name: &str, ip: IpAddr, endpoint: Option<&str>, password: Option<&str>) -> Result<String> {
	if ip.is_multicast() || ip.is_unspecified() {
		return Err("Choose a specific local address.".into());
	}
	let mut trusted = Array::new();
	trusted.push("sqlite:/var/lib/janusd/janus.sqlite3");
	if let Some(target) = endpoint {
		if !target.starts_with('/') && password.is_none() {
			return Err("A network database requires a password.".into());
		}
		trusted.push(target);
	} else if password.is_some() {
		return Err("A database password requires an endpoint.".into());
	}
	let mut doc = DocumentMut::new();
	doc["name"] = value(name);
	doc["bind"] = value(SocketAddr::new(ip, 8421).to_string());
	doc["hive_founded"] = value(false);
	doc["database"] = table();
	doc["database"]["trusted_endpoints"] = value(trusted);
	doc["storage"] = table();
	doc["storage"]["repository_root"] = value("/var/lib/janusd/repositories");
	doc["storage"]["key_exports"] = value("/var/lib/janusd/keys");
	doc["storage"]["cache"] = value("/var/lib/janusd/cache");
	Ok(doc.to_string())
}
