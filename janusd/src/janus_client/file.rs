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
	pub servers: List,
	pub identity: Identity,
	pub backup_roots: Option<String>,
	pub restore_roots: Option<String>,
}
impl Client {
	pub fn roots(&self) -> (String, String) {
		let root = |v: &Option<String>, key| v.clone().or_else(|| env::var(key).ok()).unwrap_or_default();
		(
			root(&self.backup_roots, "JANUSD_BACKUP_ROOTS"),
			root(&self.restore_roots, "JANUSD_RESTORE_ROOTS"),
		)
	}
}
fn path() -> PathBuf {
	env::var_os("JANUSD_CONFIG")
		.unwrap_or_else(|| "/etc/janusd.toml".into())
		.into()
}
pub(crate) fn load() -> Result<Client, BoxError> {
	match fs::read_to_string(path()) {
		Ok(s) => toml::from_str(&s).map_err(|_| "invalid client TOML".into()),
		Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Client::default()),
		Err(e) => Err(e.into()),
	}
}
pub(crate) fn store(old: &Client, new: &Client) -> Result<(), BoxError> {
	use std::io::Write;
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
	Ok(())
}
