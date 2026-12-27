// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Import active clients and exclusions together, never resurrecting a removed identity.
pub(in crate::janus_host) fn seed(
	doc: &mut DocumentMut,
	c: &Server,
	clients: Vec<(IpAddr, String)>,
	mut revoked: BTreeSet<String>,
) -> Result<()> {
	if !c.clients.is_empty() || !c.replicas.is_empty() || clients.is_empty() {
		return Err("not an initial peer".into());
	}
	revoked.extend(c.revoked.iter().cloned());
	let mut known = BTreeSet::new();
	for (ip, pem) in clients {
		let id = identity(&pem)?;
		if revoked.contains(&id) || !known.insert(id.clone()) {
			return Err("conflicting member identity".into());
		}
		add(doc, c, &id, ip, pem)?;
	}
	doc["revoked"] = value(revoked.iter().map(String::as_str).collect::<toml_edit::Array>());
	Ok(())
}
