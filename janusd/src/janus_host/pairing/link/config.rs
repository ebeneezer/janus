// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn document(file: &File, own: &Card, peer: &Card) -> Result<DocumentMut> {
	let mut doc = file.raw.parse::<DocumentMut>()?;
	if file.cfg.outbound_cert.is_none() {
		doc["outbound_cert"] = value(&own.certificate)
	}
	doc.remove("pairing");
	peer.insert(&file.cfg, &mut doc)?;
	Ok(doc)
}

pub(super) fn check(doc: &DocumentMut) -> Result<Server> {
	let next = Server::parse(&doc.to_string())?;
	devices::load(&next, None)?;
	tls::server(&next.members, false)?;
	for name in next.replicas.keys() {
		tls::outbound(&next, name)?;
	}
	Ok(next)
}

/// Use the ordinary locked, observed activation, including its rollback path.
pub(super) async fn install(file: &File, doc: DocumentMut) -> Result<()> {
	let next = check(&doc)?;
	crate::janus_host::save::install(file, &doc.to_string(), next).await?;
	Ok(())
}

#[derive(Serialize, Deserialize)]
pub(super) struct Seeds {
	clients: Vec<(std::net::IpAddr, String)>,
	revoked: std::collections::BTreeSet<String>,
}
impl Seeds {
	pub(super) fn snapshot(c: &Server) -> Result<Self> {
		let clients = crate::janus_hive::client_pins(c);
		if clients.len() != c.clients.len() || clients.is_empty() {
			return Err("missing client identity".into());
		}
		Ok(Self {
			clients,
			revoked: c.revoked.clone(),
		})
	}
	pub(super) fn apply(self, c: &Server, doc: &mut DocumentMut) -> Result<()> {
		crate::janus_host::member::seed(doc, c, self.clients, self.revoked)
	}
}
