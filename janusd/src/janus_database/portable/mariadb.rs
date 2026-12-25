// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod login;
pub(super) async fn connect(d: &Database, name: &str) -> Result<Db> {
	let mut c = login::options(d, name)?.disable_statement_logging().connect().await?;
	query("SET SESSION max_recursive_iterations=65536")
		.execute(&mut c)
		.await?;
	query("SET SESSION TRANSACTION ISOLATION LEVEL REPEATABLE READ")
		.execute(&mut c)
		.await?;
	query("SET SESSION sql_mode='STRICT_ALL_TABLES,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION'")
		.execute(&mut c)
		.await?;
	Ok(c)
}

pub(super) async fn prepare(d: &Database) -> Result<()> {
	let mut admin = connect(d, "").await?;
	let v: String = query_scalar("SELECT VERSION()").fetch_one(&mut admin).await?;
	if !v.contains("MariaDB") {
		return Err("MariaDB required".into());
	}
	for (name, scope) in [(&d.catalog, "catalog"), (&d.state, "state")] {
		// validate() admits only ASCII lowercase letters, digits and underscores.
		let ddl = format!("CREATE DATABASE IF NOT EXISTS `{name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_nopad_bin");
		query(sqlx::AssertSqlSafe(ddl)).execute(&mut admin).await?;
		let mut c = connect(d, name).await?;
		let locked: Option<i64> = query_scalar("SELECT GET_LOCK(CONCAT('janus:',database()),3)")
			.fetch_one(&mut c)
			.await?;
		if locked != Some(1) {
			return Err("database setup busy".into());
		}
		schema::install(&mut c, scope).await?;
		c.close().await?;
	}
	Ok(())
}
