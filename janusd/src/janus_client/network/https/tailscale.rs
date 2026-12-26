// SPDX-License-Identifier: GPL-3.0-or-later
//! Only use the name authorized by the local daemon for this exact node.
use super::{Certificate, Result, SocketAddr};
use crate::janus_catalog::transport::contact::valid;
mod localapi;
mod status;
#[cfg(test)]
mod tests;

/// Discover an active, certificate-enabled MagicDNS name on this listener.
pub(super) async fn detect(addr: SocketAddr) -> Option<String> {
	let data = localapi::get("status?peers=false", 2).await.ok()?;
	status::name(&data, addr.ip().to_canonical())
}

/// Fetch the detected name's key and chain. The common HTTPS loader verifies both.
pub(super) async fn obtain(host: &str) -> Result<Certificate> {
	if !valid(host) || host.ends_with('.') {
		return Err("invalid Tailscale name".into());
	}
	let data = localapi::get(&format!("cert/{host}?type=pair"), 60).await?;
	pair(host, std::str::from_utf8(&data)?)
}

// LocalAPI returns the private key first. Never include secret bytes in errors.
fn pair(host: &str, data: &str) -> Result<Certificate> {
	let start = data
		.find("-----BEGIN CERTIFICATE-----")
		.ok_or("missing Tailscale chain")?;
	let (key, chain) = data.split_at(start);
	if !key.ends_with(" PRIVATE KEY-----\n") || key.matches("-----BEGIN ").count() != 1 || chain.contains("PRIVATE KEY")
	{
		return Err("invalid Tailscale key pair".into());
	}
	Ok(Certificate {
		name: host.to_owned(),
		key: key.to_owned(),
		chain: chain.to_owned(),
		local: false,
	})
}
