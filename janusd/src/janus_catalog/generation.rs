// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, database::Postgres};
use std::collections::BTreeMap;
use tokio_postgres::{Config, NoTls};

pub(crate) type Versions = BTreeMap<String, String>;
pub(crate) fn reader(c: &crate::configuration::Server) -> Result<Config> {
	Ok(Postgres::new(c)?.cfg)
}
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
