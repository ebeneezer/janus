// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
/// Apply tombstones first. On activation a fresh worker will fetch any new pins.
pub(crate) async fn merge(revoked: BTreeSet<String>, clients: Vec<(IpAddr, String)>) -> Result<()> {
	let guard = save::WRITER.lock().await;
	let file = File::load()?;
	let c = &file.cfg;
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
