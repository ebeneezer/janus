// SPDX-License-Identifier: GPL-3.0-or-later
use crate::BoxError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, net::SocketAddr, path::PathBuf};
pub(crate) type List = BTreeMap<String, SocketAddr>;
pub(crate) type Identity = BTreeMap<String, String>;
#[derive(Default, Serialize, Deserialize, PartialEq, Clone)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Client {
	pub bind: Option<String>,
	pub tailscale: bool,
	pub web_interfaces: Option<Vec<String>>,
	pub servers: List,
	pub identity: Identity,
	pub backup_roots: Option<String>,
	pub restore_roots: Option<String>,
}
fn path() -> PathBuf {
	env::var_os("JANUSD_CONFIG")
		.unwrap_or_else(|| "/etc/janusd.toml".into())
		.into()
}
pub(crate) fn load() -> Result<Client, BoxError> {
	let strict = cfg!(target_os = "macos") && env::var_os("JANUSD_CONFIG").is_some();
	match fs::read_to_string(path()) {
		Ok(s) if strict && s.lines().all(|l| l.trim().is_empty() || l.trim().starts_with('#')) => {
			Err("empty client settings".into())
		}
		Ok(s) => toml::from_str(&s)
			.map(Client::normalize)
			.map_err(|_| "invalid client TOML".into()),
		Err(e) if !strict && e.kind() == std::io::ErrorKind::NotFound => Ok(Client::default().normalize()),
		Err(e) => Err(e.into()),
	}
}
pub(crate) fn store(old: &Client, new: &Client) -> Result<(), BoxError> {
	use std::io::Write;
	static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
	let guard = LOCK.lock().map_err(|_| "client settings busy")?;
	let file = if path().try_exists()? {
		path().canonicalize()?
	} else {
		path()
	};
	let dir = file.parent().ok_or("missing directory")?;
	let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
	tmp.write_all(toml::to_string(new)?.as_bytes())?;
	tmp.as_file().sync_all()?;
	if load()? != *old {
		return Err("configuration changed".into());
	}
	tmp.persist(file.as_path())?;
	fs::File::open(dir)?.sync_all()?;
	drop(guard);
	Ok(())
}
