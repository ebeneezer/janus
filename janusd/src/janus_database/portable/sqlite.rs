// SPDX-License-Identifier: GPL-3.0-or-later
//! Use a private local directory. Never let SQLite create a file on a read path.
use super::*;
use std::{
	fs,
	os::unix::fs::{MetadataExt, OpenOptionsExt},
	path::Path,
};

pub(super) async fn open(d: &Database, create: bool) -> Result<Db> {
	let path = Path::new(&d.catalog);
	let dir = path.parent().ok_or("missing parent directory")?;
	let meta = dir.metadata()?;
	if dir.canonicalize()? != dir || meta.mode() & 0o077 != 0 {
		return Err("use a private local SQLite directory".into());
	}
	if create && !path.try_exists()? {
		fs::OpenOptions::new()
			.write(true)
			.create_new(true)
			.mode(0o600)
			.open(path)?;
	}
	let file = path.symlink_metadata()?;
	if !file.is_file() || file.nlink() != 1 || file.mode() & 0o077 != 0 || file.uid() != meta.uid() {
		return Err("unsafe SQLite file".into());
	}
	let mut o: AnyConnectOptions = "sqlite:///".parse()?;
	o.database_url.set_path(&d.catalog.replace('%', "%25"));
	let mut c = o.disable_statement_logging().connect().await?;
	query("PRAGMA trusted_schema=OFF").execute(&mut c).await?;
	query("PRAGMA busy_timeout=10000").execute(&mut c).await?;
	query("PRAGMA temp_store=MEMORY").execute(&mut c).await?;
	let mode: String = query_scalar("PRAGMA journal_mode").fetch_one(&mut c).await?;
	if mode != "delete" {
		return Err("SQLite rollback journal required".into());
	}
	Ok(c)
}

pub(super) async fn prepare(d: &Database) -> Result<()> {
	let mut c = open(d, true).await?;
	let mut tx = c.begin_with("BEGIN IMMEDIATE").await?;
	schema::install(&mut tx, "local", Backend::Sqlite).await?;
	tx.commit().await?;
	Ok(())
}
