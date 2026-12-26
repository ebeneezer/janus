// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Hub, Remote, Result, directory, invite::Ticket};
use crate::{
	janus_catalog::tls,
	janus_client::file::{self, Identity},
};
static JOIN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
#[cfg_attr(target_os = "android", path = "../../../android/src/identity.rs")]
mod identity;
mod proof;

pub(super) async fn enter(h: Hub, key: String) -> Result<()> {
	let _guard = JOIN.try_lock()?;
	let mut old = file::load()?;
	if !old.servers.is_empty() || !h.names().is_empty() {
		return Err("already joined".into());
	}
	let t = Ticket::parse(&key)?;
	let mut id = Identity::from([("ca.pem".into(), t.ca.clone())]);
	let gate = tls::connect(&id, false)?;
	if let Some(host) = &t.host {
		id.insert(format!("dns:{}", t.server), host.clone());
	}
	let retry = proof::prepare(&mut old, &mut id, &key).await?;
	let peer = Remote::load(&t.server, t.addr, tls::connect(&id, true)?, &id);
	let list = if retry && let Ok(d) = directory::fetch(&peer).await {
		d
	} else {
		proof::register(&peer, &gate, &t, &id["cert.pem"]).await?;
		let mut d = directory::fetch(&peer).await;
		if d.is_err() {
			tokio::time::sleep(std::time::Duration::from_millis(400)).await;
			d = directory::fetch(&peer).await;
		}
		d?
	};
	if list.name != t.server {
		return Err("wrong server".into());
	}
	let mut new = old.clone();
	new.identity = id;
	new.servers.insert(t.server.clone(), t.addr);
	file::store(&old, &new)?;
	h.add(t.server, peer);
	Ok(())
}
