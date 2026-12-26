// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use devices::Devices;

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

/// Preserve tombstones when the operator edits the TOML directly.
pub(crate) fn reconcile(old: &Server, c: Server, pins: &Devices) -> Result<Server> {
	if old.clients == c.clients && old.members == c.members && old.revoked.is_subset(&c.revoked) {
		return Ok(c);
	}
	let current = devices::load(&c, None)?;
	let mut blocked = c.revoked.clone();
	blocked.extend(old.revoked.iter().cloned());
	for p in pins.values() {
		if !p.replica && !current.values().any(|d| !d.replica && d.id == p.id) {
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
	let mut doc: DocumentMut = file.raw.parse()?;
	prune(&mut doc, &current, &blocked);
	if let Some(t) = doc.get_mut("members").and_then(|v| v.as_table_like_mut()) {
		for name in old.clients.keys().filter(|n| !current.contains_key(*n)) {
			t.remove(name);
		}
	}
	let raw = doc.to_string();
	let next = Server::parse(&raw)?;
	file.replace(&file.raw, &raw)?;
	Ok(next)
}
