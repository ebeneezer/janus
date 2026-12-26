// SPDX-License-Identifier: GPL-3.0-or-later
//! Only authenticated peers can advertise server contacts.
use super::{Hub, Json, Remote, Result};
use crate::{
	configuration::Server,
	janus_client::file::{self, List},
};
use serde::{Deserialize, Serialize};
use tokio::time::{Duration, timeout};
pub(crate) mod contact;
pub(crate) use contact::observe;
mod share;
pub(super) use share::share;

#[derive(Serialize, Deserialize)]
pub(super) struct Directory {
	pub name: String,
	servers: List,
	#[serde(default)]
	pub roots: file::Identity,
	#[serde(default)]
	pub contacts: file::Identity,
}
pub(super) async fn fetch(p: &Remote) -> Result<Directory> {
	let r = p.send(hyper::Request::get("/api/hive/servers"), vec![]);
	Ok(serde_json::from_value(timeout(Duration::from_secs(5), r).await??)?)
}
pub(super) async fn discover(h: &Hub, host: &str) -> Result<bool> {
	let p = h.peer(host).ok_or("offline")?;
	let list = fetch(&p).await?;
	if list.name != host {
		return Err("server renamed".into());
	}
	if let Some(dns) = list.contacts.get(host) {
		super::discovery::learn(host, &p, dns)?;
	}
	let mut complete = true;
	for (name, addr) in &list.servers {
		if janusd::janus_ident::validate_name(name).is_err() {
			continue;
		}
		if let Some(peer) = h.peer(name) {
			if let Some(dns) = list.contacts.get(name)
				&& *addr == peer.address
			{
				super::discovery::learn(name, &peer, dns)?;
			}
		} else if !super::discovery::add(h, host, &p, name.clone(), *addr, &list).await? {
			complete = false
		}
	}
	Ok(complete)
}
