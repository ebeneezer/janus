// SPDX-License-Identifier: GPL-3.0-or-later
use super::{ACTIVE, Result, Server, Value, edit::Host, json};
use aws_lc_rs::digest::{SHA256, digest};
use std::{fs, io::Write, path::PathBuf};

pub(super) struct File {
	path: PathBuf,
	pub revision: String,
	pub raw: String,
	pub cfg: Server,
}
impl File {
	pub fn load() -> Result<Self> {
		let file = Self::local()?;
		if ACTIVE.borrow().as_ref() != Some(&file.cfg) {
			return Err("Server settings pending or rejected. Reload.");
		}
		Ok(file)
	}
	pub fn local() -> Result<Self> {
		let path = std::env::var_os("JANUSD_CONFIG").unwrap_or_else(|| "/etc/janusd.toml".into());
		let path = fs::canonicalize(path).map_err(|_| "Missing server file.")?;
		let raw = fs::read_to_string(&path).map_err(|_| "Cannot read server file.")?;
		let cfg = Server::parse(&raw).map_err(|_| "Invalid server file.")?;

		let revision = format!("{:?}", digest(&SHA256, raw.as_bytes()));
		Ok(Self {
			path,
			revision,
			raw,
			cfg,
		})
	}
	pub fn response(&self) -> Value {
		json!({"revision":self.revision,"host":Host::from(&self.cfg)})
	}
	pub fn replace(&self, expected: &str, data: &str) -> std::io::Result<()> {
		let dir = self.path.parent().unwrap();
		let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
		tmp.write_all(data.as_bytes())?;
		tmp.as_file().sync_all()?;
		if fs::read_to_string(&self.path)? != expected {
			return Err(std::io::Error::other("changed"));
		}
		tmp.persist(&self.path)?;
		fs::File::open(dir)?.sync_all()
	}
}
