// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server};
use serde::{Deserialize, Serialize};
use std::{
	collections::BTreeMap,
	net::{IpAddr, SocketAddr},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Update {
	pub revision: String,
	pub host: Host,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Host {
	name: String,
	bind: Option<String>,
	borg_version: Option<String>,
	loglevel: Option<u8>,
	indexer: crate::janus_index::Settings,
	#[serde(default)]
	backup: Option<super::Policy>,
	clients: BTreeMap<String, IpAddr>,
	replicas: BTreeMap<String, SocketAddr>,
}
impl From<&Server> for Host {
	fn from(c: &Server) -> Self {
		Self {
			name: c.name.clone(),
			bind: c.bind.clone(),
			borg_version: c.borg_version.clone(),
			loglevel: c.loglevel,
			indexer: c.indexer.clone(),
			backup: Some(c.backup.clone()),
			clients: c.clients.clone(),
			replicas: c.replicas.clone(),
		}
	}
}
impl Host {
	pub fn render(&self, raw: &str, old: &Server) -> Result<String> {
		let mut doc = raw
			.parse::<toml_edit::DocumentMut>()
			.map_err(|_| "Invalid server file.")?;
		let encode = |h: &Host| toml_edit::ser::to_document(h).map_err(|_| "Invalid settings.");
		let before = encode(&Self::from(old))?;
		let mut after = encode(self)?;
		after.remove("borg_version");
		doc.remove("borg_version");
		if let Some(backup) = doc.get_mut("backup").and_then(toml_edit::Item::as_table_like_mut) {
			backup.remove("quota_gb");
		}
		if self.backup.is_none() {
			after["backup"] = before["backup"].clone();
		}
		for (k, _) in before.iter() {
			if !after.contains_key(k) {
				doc.remove(k);
			}
		}
		for (key, item) in after.iter() {
			if before.get(key).map(ToString::to_string) != Some(item.to_string()) {
				super::format::replace(doc.as_table_mut(), key, item);
			}
		}
		Ok(doc.to_string())
	}
}
