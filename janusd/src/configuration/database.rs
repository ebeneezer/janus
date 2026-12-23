// SPDX-License-Identifier: GPL-3.0-or-later
//! The server TOML supplies addresses. System credentials contain passwords only.
use serde::Deserialize;
use tokio_postgres::Config;

#[derive(Clone, Deserialize, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Database {
	pub catalog: String,
	pub state: String,
	pub indexer: String,
}

type Result<T> = std::result::Result<T, crate::BoxError>;

fn parse(s: &str) -> Result<Config> {
	let config: Config = s.parse().map_err(|_| "invalid database settings")?;
	if config.get_password().is_some() || config.get_hosts().is_empty() {
		return Err("supply a database host and keep secrets outside TOML".into());
	}
	Ok(config)
}

impl Database {
	pub fn validate(&self) -> Result<()> {
		for s in [&self.catalog, &self.state, &self.indexer] {
			if !s.is_empty() {
				parse(s)?;
			}
		}
		Ok(())
	}
	pub fn connection(&self, role: &str) -> Result<Config> {
		let source = match role {
			"postgres" => &self.catalog,
			"state" => &self.state,
			"indexer" => &self.indexer,
			_ => return Err("unknown database connection".into()),
		};
		let mut c = parse(source)?;
		if let Some(password) = crate::janus_catalog::secret::get(role)? {
			if password.is_empty() {
				return Err("empty database secret".into());
			}
			c.password(password);
		} else if c
			.get_hosts()
			.iter()
			.any(|h| matches!(h, tokio_postgres::config::Host::Tcp(_)))
		{
			return Err("missing database secret".into());
		}
		Ok(c)
	}
}
