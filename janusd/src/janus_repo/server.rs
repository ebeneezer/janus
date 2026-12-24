// SPDX-License-Identifier: GPL-3.0-or-later

//! Named roots of the backup forest.

use serde::{Deserialize, Serialize};

use super::{Error, RepoStore};
use crate::{janus_ident::validate_name, janus_kv::Key};

/// A Borg host, independent of the client process and the backup source.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
	/// Configuration format.
	pub schema_version: u64,
	/// Stable server name in this network.
	pub name: String,
	/// DNS name or address.
	pub host: String,
	/// Borg SSH port.
	pub port: u16,
	/// Discard the obsolete version field when reading older records.
	#[serde(default, rename = "borg_version", skip_serializing)]
	pub legacy_series: Option<serde::de::IgnoredAny>,
}

impl RepoStore {
	/// Look up one server by its stable name.
	pub async fn server(&self, name: &str) -> Result<Option<Server>, Error> {
		validate_name(name).map_err(Error::InvalidName)?;
		let key = Key::from_parts(&["server", name])?;
		Ok(self
			.kv
			.get(&key)
			.await?
			.map(|bytes| serde_json::from_slice(&bytes))
			.transpose()?)
	}

	/// Store the server address shared by its repositories.
	pub async fn put_server(&self, name: &str, server: &Server) -> Result<(), Error> {
		validate_name(name).map_err(Error::InvalidName)?;
		if name != server.name
			|| server.schema_version != 1
			|| server.port == 0
			|| server.host.is_empty()
			|| server.host.len() > 253
			|| !server
				.host
				.bytes()
				.all(|c| c.is_ascii_alphanumeric() || b".-:".contains(&c))
		{
			return Err(Error::InvalidValue("invalid Borg server".into()));
		}
		self
			.kv
			.put(Key::from_parts(&["server", name])?, serde_json::to_vec(server)?)
			.await?;
		Ok(())
	}
}
