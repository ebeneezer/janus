// SPDX-License-Identifier: GPL-3.0-or-later
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, net::IpAddr, path::PathBuf};

#[derive(Deserialize, Default, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Server {
	pub name: String,
	pub loglevel: Option<u8>,
	#[serde(default)]
	pub indexer: crate::janus_index::Settings,
	pub borg_version: Option<String>,
	pub bind: Option<String>,
	#[serde(default)]
	pub clients: BTreeMap<String, IpAddr>,
	#[serde(default)]
	pub replicas: BTreeMap<String, std::net::SocketAddr>,
	#[serde(default)]
	pub repositories: BTreeMap<String, PathBuf>,
}

impl Server {
	pub fn load() -> Result<Self, super::BoxError> {
		let custom = env::var_os("JANUSD_CONFIG");
		let path = custom.clone().unwrap_or_else(|| "/etc/janusd.toml".into());
		let raw = match fs::read_to_string(&path) {
			Ok(v) => v,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound && custom.is_none() => return Ok(Self::default()),
			Err(e) => return Err(e.into()),
		};
		Self::parse(&raw)
	}
	pub fn parse(raw: &str) -> Result<Self, super::BoxError> {
		let cfg: Self = toml::from_str(raw).map_err(|_| "invalid janusd TOML")?;
		janusd::janus_ident::validate_name(&cfg.name)?;
		if let Some(n) = cfg.loglevel
			&& !(1..=4).contains(&n)
		{
			return Err("loglevel must be 1 to 4".into());
		}
		if cfg.indexer.enabled
			&& (cfg.borg_version.as_deref() != Some("1") || !(1..=86400).contains(&cfg.indexer.interval_seconds))
		{
			return Err("Indexer needs Borg 1.4 and a 1..86400 second interval".into());
		}
		if !matches!(cfg.borg_version.as_deref(), None | Some("1" | "2")) {
			return Err("invalid Borg series".into());
		}
		for (key, path) in &cfg.repositories {
			janusd::janus_ident::validate_name(key)?;
			if !path.is_absolute() {
				return Err("absolute repository path required".into());
			}
		}
		Ok(cfg)
	}
}
