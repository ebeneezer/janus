// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Hub, Remote, Result, directory::fetch};
use crate::{janus_catalog::tls, janus_client::file};
use std::net::SocketAddr;

pub(super) async fn add(
	h: &Hub,
	host: &str,
	p: &Remote,
	name: String,
	address: SocketAddr,
	roots: &file::Identity,
) -> Result<bool> {
	let prior = file::load()?;
	let mut identity = prior.identity.clone();
	let key = format!("ca:{name}");
	if let Some(ca) = roots.get(&name) {
		identity.insert(key.clone(), ca.clone());
	}
	let peer = Remote {
		address,
		tls: tls::for_host(&identity, &name, &p.tls)?,
	};
	if !fetch(&peer).await.is_ok_and(|v| v.name == name) {
		return Ok(false);
	}
	static WRITE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
	let _guard = WRITE.lock().await;
	let old = file::load()?;
	if old.servers.contains_key(&name) {
		return Ok(h.peer(&name).is_some());
	}
	if old.servers.get(host) != Some(&p.address)
		|| old.identity != prior.identity
		|| old.servers.values().any(|v| *v == address)
	{
		return Ok(false);
	}
	let mut new = old.clone();
	if let Some(ca) = roots.get(&name) {
		new.identity.insert(key, ca.clone());
	}
	new.servers.insert(name.clone(), address);
	file::store(&old, &new)?;
	tracing::info!(%name,"verified Hive server discovered");
	h.add(name, peer);
	Ok(true)
}
