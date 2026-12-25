// SPDX-License-Identifier: GPL-3.0-or-later
mod database;
mod render;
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
	#[serde(default, skip_serializing_if = "Option::is_none")]
	database: Option<crate::configuration::Database>,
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
			database: Some(c.database.public_settings()),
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
