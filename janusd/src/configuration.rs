// SPDX-License-Identifier: GPL-3.0-or-later
use serde::Deserialize;
use std::{collections::BTreeMap, net::IpAddr, path::PathBuf};

#[derive(Deserialize, Default, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Server {
	pub name: String,
	/// Absent on pre-provisioned servers.
	pub hive_founded: Option<bool>,
	pub web_ca: Option<WebCa>,
	#[serde(default)]
	pub storage: Storage,
	#[serde(default)]
	pub database: Database,
	#[serde(default)]
	pub backup: crate::janus_host::Policy,
	pub loglevel: Option<u8>,
	#[serde(default)]
	pub indexer: crate::janus_index::Settings,
	pub borg_version: Option<String>,
	pub bind: Option<String>,
	#[serde(default)]
	pub members: crate::janus_client::file::Identity,
	#[serde(default)]
	pub revoked: std::collections::BTreeSet<String>,
	#[serde(default)]
	pub clients: BTreeMap<String, IpAddr>,
	#[serde(default)]
	pub replicas: BTreeMap<String, std::net::SocketAddr>,
	#[serde(default)]
	pub replica_ca: crate::janus_client::file::Identity,
	pub outbound_cert: Option<String>,
	pub pairing: Option<String>,
	#[serde(default)]
	pub repositories: BTreeMap<String, PathBuf>,
	#[serde(default)]
	pub retired: BTreeMap<String, crate::janus_host::Retired>,
	#[serde(default)]
	pub repository_ids: BTreeMap<String, String>,
}

pub(crate) mod borg;
mod database;
mod load;
mod web_ca;
pub(crate) use database::{Backend, Database};
pub(crate) use web_ca::WebCa;

#[derive(Deserialize, Default, Clone, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Storage {
	pub repository_root: Option<PathBuf>,
	pub existing_root: Option<PathBuf>,
	pub key_exports: Option<PathBuf>,
	#[serde(rename = "release_dir")]
	retired: serde::de::IgnoredAny,
	pub cache: Option<PathBuf>,
}

impl Server {
	/// Resolve the server listener. A command line override takes precedence.
	pub(crate) fn listener(&self, cli: Option<&str>) -> String {
		cli.or(self.bind.as_deref()).unwrap_or(crate::args::DEFAULT_BIND).into()
	}
}
