// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Database, Result};
use tokio_postgres::{Client, NoTls};
mod provision;
mod schema;
mod verify;
pub(super) async fn open(d: &Database, name: &str) -> Result<Client> {
	let mut config = d.connection(name)?;
	config
		.application_name("janusd-setup")
		.options("-csearch_path=pg_catalog -clock_timeout=3000 -cstatement_timeout=12000");
	let (db, conn) = config.connect(NoTls).await?;
	tokio::spawn(async move {
		let _ = conn.await;
	});
	Ok(db)
}

pub(super) async fn prepare(d: &Database) -> Result<()> {
	let control = open(d, "postgres").await?;
	let safe: bool = control
		.query_one(
			"SELECT rolcreatedb AND NOT (rolsuper OR rolcreaterole OR rolreplication OR rolbypassrls)
 FROM pg_roles WHERE rolname=current_user",
			&[],
		)
		.await?
		.get(0);
	if !safe {
		return Err("Use a dedicated LOGIN with CREATEDB and no administrative privileges.".into());
	}
	control
		.query_one("SELECT pg_advisory_lock(7471358,hashtext(current_user::text))", &[])
		.await?;
	let names = if d.catalog == d.state {
		vec![&d.catalog]
	} else {
		vec![&d.catalog, &d.state]
	};
	let mut plans = Vec::new();
	for name in names {
		plans.push(provision::plan(&control, d, name).await?);
	}
	for plan in plans {
		plan.apply(&control, d).await?;
	}
	Ok(())
}
pub(super) async fn idle(c: &crate::configuration::Server) -> Result<bool> {
	let db = open(&c.database, &c.database.state).await?;
	Ok(db
		.query_opt(
			"SELECT 1 FROM hive.definition WHERE server=$1 AND header#>>'{run,state}'='running' LIMIT 1",
			&[&c.name],
		)
		.await?
		.is_none())
}
