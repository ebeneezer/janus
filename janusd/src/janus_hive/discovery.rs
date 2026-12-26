// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Hub, Remote, Result,
	directory::{Directory, fetch},
};
use crate::{
	janus_catalog::{tls, transport::contact::valid},
	janus_client::file,
};
use std::net::SocketAddr;
static WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());
pub(super) fn learn(name: &str, peer: &Remote, dns: &str) -> Result<()> {
	if !valid(dns) {
		return Ok(());
	}
	let _guard = WRITE.lock().unwrap();
	let old = file::load()?;
	let key = format!("dns:{name}");
	if old.servers.get(name) == Some(&peer.address) && old.identity.get(&key).map(String::as_str) != Some(dns) {
		let mut new = old.clone();
		new.identity.insert(key, dns.into());
		file::store(&old, &new)?;
		peer.learn(dns.into());
	}
	Ok(())
}
pub(super) async fn add(
	h: &Hub,
	host: &str,
	p: &Remote,
	name: String,
	address: SocketAddr,
	list: &Directory,
) -> Result<bool> {
	let prior = file::load()?;
	let mut id = prior.identity.clone();
	if let Some(ca) = list.roots.get(&name) {
		id.insert(format!("ca:{name}"), ca.clone());
	}
	if let Some(dns) = list.contacts.get(&name).filter(|s| valid(s)) {
		id.insert(format!("dns:{name}"), dns.clone());
	}
	let peer = Remote::load(&name, address, tls::for_host(&id, &name, &p.tls)?, &id);
	if !fetch(&peer).await.is_ok_and(|v| v.name == name) {
		return Ok(false);
	}
	let _guard = WRITE.lock().unwrap();
	let old = file::load()?;
	if old.servers.get(host) != Some(&p.address)
		|| old.identity != prior.identity
		|| old.servers.contains_key(&name)
		|| old.servers.values().any(|v| *v == address)
	{
		return Ok(false);
	}
	let mut new = old.clone();
	new.identity = id;
	new.servers.insert(name.clone(), address);
	file::store(&old, &new)?;
	h.add(name, peer);
	Ok(true)
}
