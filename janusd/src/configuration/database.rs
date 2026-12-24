// SPDX-License-Identifier: GPL-3.0-or-later
//! Server TOML supplies addresses. Credentials supply passwords and the PostgreSQL CA.
use crate::janus_catalog::{postgres, secret};
use serde::Deserialize;
use tokio_postgres::{
	Config,
	config::{Host, SslMode},
};

#[derive(Clone, Deserialize, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Database {
	pub catalog: String,
	pub state: String,
	pub indexer: String,
}

type Result<T> = std::result::Result<T, crate::BoxError>;

fn parse(s: &str) -> Result<Config> {
	let mut config: Config = s.parse().map_err(|_| "invalid database settings")?;
	if config.get_password().is_some() {
		return Err("keep database secrets outside TOML".into());
	}
	let hosts = config.get_hosts();
	if hosts.is_empty() || !hosts.iter().all(|h| matches!(h, Host::Tcp(name) if !name.is_empty())) {
		return Err("supply a database TCP host for certificate verification".into());
	}
	if config.get_ssl_mode() == SslMode::Disable {
		return Err("PostgreSQL requires TLS".into());
	}
	config.ssl_mode(SslMode::Require);
	Ok(config)
}

impl Database {
	/// Check every configured role before accepting a reload.
	pub fn validate(&self) -> Result<()> {
		for s in [&self.catalog, &self.state, &self.indexer] {
			if !s.is_empty() {
				parse(s)?;
			}
		}
		Ok(())
	}

	/// Bind the role to its private credentials.
	pub fn connection(&self, role: &str) -> Result<Config> {
		let source = match role {
			"postgres" => &self.catalog,
			"state" => &self.state,
			"indexer" => &self.indexer,
			_ => return Err("unknown database connection".into()),
		};
		let mut c = parse(source)?;
		postgres::connector()?;
		let password = secret::read(role)?;
		if password.is_empty() {
			return Err("empty database secret".into());
		}
		c.password(password);
		Ok(c)
	}
}

#[cfg(test)]
mod tests;
