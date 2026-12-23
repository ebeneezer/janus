// SPDX-License-Identifier: GPL-3.0-or-later
use super::Server;
use std::{env, fs};
impl Server {
	pub fn load() -> Result<Self, crate::BoxError> {
		let custom = env::var_os("JANUSD_CONFIG");
		let path = custom.clone().unwrap_or_else(|| "/etc/janusd.toml".into());
		let raw = match fs::read_to_string(&path) {
			Ok(v) => v,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound && custom.is_none() => return Ok(Self::default()),
			Err(e) => return Err(e.into()),
		};
		Self::parse(&raw)
	}
	pub fn parse(raw: &str) -> Result<Self, crate::BoxError> {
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
		if !cfg.backup.valid() {
			return Err("invalid backup settings".into());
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
		for p in [
			&cfg.storage.repository_root,
			&cfg.storage.existing_root,
			&cfg.storage.key_exports,
			&cfg.storage.release_dir,
			&cfg.storage.cache,
		]
		.into_iter()
		.flatten()
		{
			if !p.is_absolute() || p.parent().is_none() || p.components().any(|c| c == std::path::Component::ParentDir) {
				return Err("invalid storage path".into());
			}
		}
		cfg.database.validate()?;
		Ok(cfg)
	}
}
