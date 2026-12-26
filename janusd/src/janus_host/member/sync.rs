// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
/// Apply tombstones first. On activation a fresh worker will fetch any new pins.
pub(crate) async fn merge(
	source: std::net::SocketAddr,
	revoked: BTreeSet<String>,
	clients: Vec<(IpAddr, String)>,
) -> Result<()> {
	let guard = save::WRITER.lock().await;
	let file = File::load()?;
	let c = &file.cfg;
	if !c.replicas.values().any(|addr| *addr == source) {
		return Err("removed replica".into());
	}
	let pins = devices::load(c, None)?;
	let mut doc = file.raw.parse()?;
	if !revoked.is_subset(&c.revoked) {
		let mut blocked = c.revoked.clone();
		blocked.extend(revoked);
		revoke::prune(&mut doc, &pins, &blocked);
	} else {
		let mut known: BTreeSet<_> = pins.values().map(|p| p.id.clone()).collect();
		let mut changed = false;
		for (ip, pem) in clients {
			let id = identity(&pem)?;
			if !c.revoked.contains(&id) && known.insert(id.clone()) {
				add(&mut doc, c, &id, ip, pem)?;
				changed = true;
			}
		}
		if !changed {
			return Ok(());
		}
	}
	store(&file, doc).await?;
	drop(guard);
	Ok(())
}
/// Persist the old certificate's fingerprint in the same write as its removal.
pub(crate) fn removed(
	doc: &mut DocumentMut,
	old: &Server,
	clients: &std::collections::BTreeMap<String, IpAddr>,
) -> Result<()> {
	if old.clients.keys().any(|k| !clients.contains_key(k)) {
		let pins = devices::load(old, None)?;
		let mut blocked = old.revoked.clone();
		for k in old.clients.keys().filter(|k| !clients.contains_key(*k)) {
			blocked.insert(pins[k].id.clone());
		}
		revoke::prune(doc, &pins, &blocked);
	}
	Ok(())
}
