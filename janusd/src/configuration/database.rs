// SPDX-License-Identifier: GPL-3.0-or-later
//! One service identity per server. Only the selected adapter interprets its parameters.
use serde::{Deserialize, Serialize};
mod adapters;
mod validate;
type Result<T> = std::result::Result<T, crate::BoxError>;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Backend {
	Postgresql,
	Mariadb,
	Mysql,
	Sqlite,
}

fn port() -> u16 {
	5432
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Database {
	pub backend: Option<Backend>,
	#[serde(default)]
	pub host: String,
	#[serde(default = "port")]
	pub port: u16,
	#[serde(default)]
	pub user: String,
	#[serde(default)]
	pub catalog: String,
	#[serde(default)]
	pub state: String,
	#[serde(default, skip_serializing)]
	pub trusted_endpoints: Vec<String>,
}
impl Default for Database {
	fn default() -> Self {
		Self {
			backend: None,
			host: String::new(),
			port: port(),
			user: String::new(),
			catalog: String::new(),
			state: String::new(),
			trusted_endpoints: Vec::new(),
		}
	}
}

impl Database {
	pub fn public_settings(&self) -> Self {
		Self {
			trusted_endpoints: Vec::new(),
			..self.clone()
		}
	}
	/// All access paths use the same login and credential, including the indexer.
	pub fn connection(&self, name: &str) -> Result<tokio_postgres::Config> {
		let Some(Backend::Postgresql) = self.backend else {
			return Err("missing database backend".into());
		};
		let mut c = tokio_postgres::Config::new();
		c.host(&self.host).port(self.port).user(&self.user).dbname(name);
		if let Some(password) = crate::janus_catalog::secret::get("database")? {
			if password.is_empty() {
				return Err("empty database credential".into());
			}
			c.password(password);
		} else if !self.host.starts_with('/') {
			return Err("missing database credential".into());
		}
		Ok(c)
	}
}
