// SPDX-License-Identifier: GPL-3.0-or-later
use crate::BoxError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, net::SocketAddr};
pub(crate) type List = BTreeMap<String, SocketAddr>;
pub(crate) type Identity = BTreeMap<String, String>;
#[derive(Default, Serialize, Deserialize, PartialEq, Clone)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Client {
	pub bind: Option<String>,
	pub tailscale: bool,
	pub paired: bool,
	// Preserve inactive web TLS configuration across HTTP-only upgrades.
	pub https: Option<toml::Table>,
	pub acme: Option<toml::Table>,
	pub web_tls: Option<toml::Table>,
	pub tls_state: Option<toml::Table>,
	pub web_interfaces: Option<Vec<String>>,
	pub servers: List,
	pub identity: Identity,
	pub backup_roots: Option<String>,
	pub restore_roots: Option<String>,
	/// Time between update checks in seconds.
	pub update_interval_seconds: Option<u64>,
	/// Backup transport codec.
	pub stream_compression: Option<crate::janus_catalog::backup::wire::Compression>,
}
pub(crate) fn load() -> Result<Client, BoxError> {
	match fs::read_to_string(path()) {
		Ok(s) => toml::from_str(&s)
			.map(Client::normalize)
			.map_err(|_| "invalid client TOML".into()),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Client::default().normalize()),
		Err(e) => Err(e.into()),
	}
}
mod storage;
use storage::path;
pub(crate) use storage::store;
impl Client {
	pub(super) fn normalize(mut self) -> Self {
		if self.bind.is_none() && self.web_interfaces.is_none() && !self.tailscale {
			self.bind = Some(crate::args::DEFAULT_BIND.into());
		}
		self
	}

	pub(super) fn roots(&self) -> (String, String) {
		let root = |v: &Option<String>, key| v.clone().or_else(|| env::var(key).ok()).unwrap_or_default();
		(
			root(&self.backup_roots, "JANUSD_BACKUP_ROOTS"),
			root(&self.restore_roots, "JANUSD_RESTORE_ROOTS"),
		)
	}
}
