// SPDX-License-Identifier: GPL-3.0-or-later
use super::valid;
use serde::Deserialize;
use std::net::IpAddr;

#[derive(Deserialize)]
struct Status {
	#[serde(rename = "BackendState")]
	state: String,
	#[serde(rename = "TUN")]
	tun: bool,
	#[serde(rename = "CurrentTailnet")]
	net: Tailnet,
	#[serde(rename = "Self")]
	node: Node,
	#[serde(rename = "TailscaleIPs")]
	addresses: Vec<IpAddr>,
	#[serde(rename = "CertDomains")]
	domains: Vec<String>,
}

#[derive(Deserialize)]
struct Tailnet {
	#[serde(rename = "MagicDNSEnabled")]
	enabled: bool,
	#[serde(rename = "MagicDNSSuffix")]
	suffix: String,
}

#[derive(Deserialize)]
struct Node {
	#[serde(rename = "Online")]
	online: bool,
	#[serde(rename = "DNSName")]
	name: String,
}

/// Require both the node's FQDN and explicit certificate authorization.
pub(super) fn name(data: &[u8], bind: IpAddr) -> Option<String> {
	let status: Status = serde_json::from_slice(data).ok()?;
	if !status.tun || status.state != "Running" || !status.node.online || !status.net.enabled {
		return None;
	}
	let host = status.node.name.strip_suffix('.')?;
	if !valid(host)
		|| !host.split_once('.')?.1.eq_ignore_ascii_case(&status.net.suffix)
		|| !status.domains.iter().any(|d| d.eq_ignore_ascii_case(host))
	{
		return None;
	}
	// Janus opens IPv6 wildcard listeners with IPV6_V6ONLY disabled.
	status
		.addresses
		.iter()
		.any(|ip| {
			!ip.is_loopback()
				&& !ip.is_unspecified()
				&& (bind == *ip || bind.is_unspecified() && (bind.is_ipv6() || ip.is_ipv4()))
		})
		.then(|| host.to_ascii_lowercase())
}
