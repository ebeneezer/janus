// SPDX-License-Identifier: GPL-3.0-or-later
use crate::BoxError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, net::SocketAddr, path::PathBuf};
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
	/// Time between update checks in seconds.
	pub update_interval_seconds: Option<u64>,
	#[cfg(any(target_os = "android", test))]
	pub workspace: Option<crate::janus_hive::Layout>,
}
mod location;
#[cfg(target_os = "android")]
pub(crate) use location::CONFIG;
use location::path;
pub(crate) fn load() -> Result<Client, BoxError> {
	match fs::read_to_string(path()) {
		Ok(s) => toml::from_str(&s)
			.map(Client::normalize)
			.map_err(|_| "invalid client TOML".into()),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Client::default().normalize()),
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
