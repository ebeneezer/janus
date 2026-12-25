// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use crate::janus_database::portable::{Area, open};
use std::collections::BTreeMap;
use tokio_postgres::{Config, NoTls};

/// Repository name to current generation.
pub(crate) type Versions = BTreeMap<String, String>;
/// Read-only PostgreSQL connection settings.
pub(crate) fn reader(c: &crate::configuration::Server) -> Result<Config> {
	let mut cfg = c.database.connection(&c.database.catalog)?;
	cfg.connect_timeout(std::time::Duration::from_secs(4)).application_name("janusd-reader")
		.options("-cdefault_transaction_read_only=on -cstatement_timeout=50000 -cjit=off -csearch_path=pg_catalog,janus_browse,catalog");
	Ok(cfg)
}
/// Published generations from PostgreSQL.
pub(crate) async fn current(c: &Config) -> Result<Versions> {
	let (db, conn) = c.connect(NoTls).await?;
	tokio::spawn(async move {
		let _ = conn.await;
	});
	let rows = db
		.query("SELECT name,generation_id::text FROM janus_browse.snapshot", &[])
		.await?;
	Ok(rows.iter().map(|row| (row.get(0), row.get(1))).collect())
}

/// All published generations for the selected SQLite or MariaDB catalog.
pub(crate) async fn portable(d: &crate::configuration::Database) -> Result<Versions> {
	let mut db = open(d, Area::Catalog).await?;
	let rows: Vec<(String, i64)> = sqlx::query_as("SELECT name,generation FROM j_repo WHERE generation>0")
		.fetch_all(&mut *db)
		.await?;
	Ok(rows.into_iter().map(|(name, id)| (name, id.to_string())).collect())
}
