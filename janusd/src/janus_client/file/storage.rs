// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, Client, load};
use std::{env, fs, path::PathBuf};
pub(super) fn path() -> PathBuf {
	env::var_os("JANUSD_CONFIG")
		.unwrap_or_else(|| "/etc/janusd.toml".into())
		.into()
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
	if old.update_interval_seconds != new.update_interval_seconds {
		super::super::interval::restore(new)?;
	}
	drop(guard);
	Ok(())
}
