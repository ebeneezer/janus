// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn import() -> Result<()> {
	let mut raw = Vec::new();
	std::io::stdin().take(32769).read_to_end(&mut raw)?;
	if raw.len() > 32768 {
		return Err("oversized card".into());
	}
	let Card {
		name,
		address,
		ca,
		certificate,
	} = serde_json::from_slice(&raw)?;
	janusd::janus_ident::validate_name(&name)?;
	let file = File::local()?;
	let c = &file.cfg;
	if c.name == name
		|| address.port() == 0
		|| address.ip().is_unspecified()
		|| address.ip().is_multicast()
		|| c.clients.contains_key(&name)
		|| c.bind.as_deref() == Some(&address.to_string())
		|| c.replicas.iter().any(|(n, a)| n != &name && *a == address)
	{
		return Err("conflicting server identity".into());
	}
	if c.outbound_cert.is_none() {
		return Err("export this server's card first".into());
	}
	if c.replicas.get(&name) == Some(&address)
		&& c.members.get(&name) == Some(&certificate)
		&& c.replica_ca.get(&name) == Some(&ca)
	{
		return Ok(());
	}
	if c.members.contains_key(&name) || c.replicas.contains_key(&name) || c.replica_ca.contains_key(&name) {
		return Err("server already registered".into());
	}
	if tls::decode(certificate.as_bytes())?.len() != 1 || tls::decode(ca.as_bytes())?.is_empty() {
		return Err("invalid server card".into());
	}
	let mut doc = file.raw.parse::<DocumentMut>()?;
	doc["replicas"][&name] = value(address.to_string());
	doc["members"][&name] = value(certificate);
	doc["replica_ca"][&name] = value(ca);
	save(&file, doc)
}
