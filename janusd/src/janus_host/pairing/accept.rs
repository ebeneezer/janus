// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn import() -> Result<()> {
	let mut raw = Vec::new();
	std::io::stdin().take(32769).read_to_end(&mut raw)?;
	if raw.len() > 32768 {
		return Err("oversized card".into());
	}
	let card: Card = serde_json::from_slice(&raw)?;
	let file = File::local()?;
	let c = &file.cfg;
	let n = &card.name;
	if c.outbound_cert.is_none() {
		return Err("export this server's card first".into());
	}
	if c.replicas.get(n) == Some(&card.address)
		&& c.members.get(n) == Some(&card.certificate)
		&& c.replica_ca.get(n) == Some(&card.ca)
	{
		return Ok(());
	}
	let mut doc = file.raw.parse()?;
	card.insert(c, &mut doc)?;
	save(&file, doc)
}
