// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use devices::Devices;
use std::collections::BTreeMap;

pub(super) fn prune(doc: &mut DocumentMut, pins: &Devices, blocked: &BTreeSet<String>) {
	for (name, pin) in pins {
		if !pin.replica && blocked.contains(&pin.id) {
			for key in ["clients", "members"] {
				if let Some(t) = doc.get_mut(key).and_then(|v| v.as_table_like_mut()) {
					t.remove(name);
				}
			}
		}
	}
	doc["revoked"] = value(blocked.iter().map(String::as_str).collect::<toml_edit::Array>());
}

/// Persist the old certificate's fingerprint in the same write as its removal.
pub(crate) fn removed(doc: &mut DocumentMut, old: &Server, clients: &BTreeMap<String, IpAddr>) -> Result<()> {
	if old.clients.keys().any(|k| !clients.contains_key(k)) {
		let pins = devices::load(old, None)?;
		let mut blocked = old.revoked.clone();
		for k in old.clients.keys().filter(|k| !clients.contains_key(*k)) {
			blocked.insert(pins[k].id.clone());
		}
		prune(doc, &pins, &blocked);
	}
	Ok(())
}

/// Preserve tombstones when the operator edits the TOML directly.
pub(crate) fn reconcile(old: &Server, c: Server, pins: &Devices) -> Result<Server> {
	let mut blocked = c.revoked.clone();
	blocked.extend(old.revoked.iter().cloned());
	for (name, p) in pins {
		if !p.replica && !c.clients.contains_key(name) {
			blocked.insert(p.id.clone());
		}
	}
	if blocked == c.revoked {
		return Ok(c);
	}
	let file = File::local()?;
	if file.cfg != c {
		return Err("configuration changed during reload".into());
	}
	let mut doc = file.raw.parse()?;
	prune(&mut doc, pins, &blocked);
	let raw = doc.to_string();
	let next = Server::parse(&raw)?;
	file.replace(&file.raw, &raw)?;
	Ok(next)
}
