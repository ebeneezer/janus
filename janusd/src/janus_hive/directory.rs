// SPDX-License-Identifier: GPL-3.0-or-later
//! Discover servers via mutually authenticated connections only.
use super::{Hub, Json, Remote, Result};
use crate::{
	configuration::Server,
	janus_client::file::{self, List},
};
use serde::{Deserialize, Serialize};
use tokio::time::{Duration, timeout};
#[derive(Serialize, Deserialize)]
pub(super) struct Directory {
	pub name: String,
	servers: List,
}
pub(super) fn share(c: &Server, app: axum::Router) -> axum::Router {
	let (name, servers) = (c.name.clone(), c.replicas.clone());
	app.route("/api/hive/changes", axum::routing::get(super::notice::changes))
		.route(
			"/api/hive/servers",
			axum::routing::get(move || async move { Json(Directory { name, servers }) }),
		)
}
pub(super) async fn fetch(p: &Remote) -> Result<Directory> {
	let r = p.send(hyper::Request::get("/api/hive/servers"), vec![]);
	Ok(serde_json::from_value(timeout(Duration::from_secs(4), r).await??)?)
}
pub(super) async fn discover(h: &Hub, host: &str) -> Result<bool> {
	let p = h.peer(host).ok_or("offline")?;
	let list = fetch(&p).await?;
	if list.name != host {
		return Err("server renamed".into());
	}
	let mut complete = true;
	for (name, address) in list.servers {
		if h.peer(&name).is_some() || janusd::janus_ident::validate_name(&name).is_err() {
			continue;
		}
		let peer = Remote {
			address,
			tls: p.tls.clone(),
		};
		if !fetch(&peer).await.is_ok_and(|v| v.name == name) {
			complete = false;
			continue;
		}
		static WRITE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
		let _guard = WRITE.lock().await;
		let old = file::load()?;
		if old.servers.contains_key(&name) || !old.servers.contains_key(host) {
			continue;
		}
		let mut new = old.clone();
		new.servers.insert(name.clone(), address);
		file::store(&old, &new)?;
		h.add(name, peer);
	}
	Ok(complete)
}
