// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared protocol, adapter-specific SQL.
use super::*;
mod login;

pub(super) fn collation(b: Backend) -> &'static str {
	if b == Backend::Mysql {
		"utf8mb4_0900_bin"
	} else {
		"utf8mb4_nopad_bin"
	}
}

pub(super) async fn connect(d: &Database, name: &str) -> Result<Lease> {
	let mut c = Lease::new(login::options(d, name)?.disable_statement_logging().connect().await?);
	let setup = if d.backend == Some(Backend::Mysql) {
		"SET SESSION cte_max_recursion_depth=65536, SESSION innodb_lock_wait_timeout=5"
	} else {
		"SET SESSION max_recursive_iterations=65536, SESSION innodb_lock_wait_timeout=5"
	};
	query(setup).execute(&mut *c).await?;
	query("SET SESSION TRANSACTION ISOLATION LEVEL REPEATABLE READ")
		.execute(&mut *c)
		.await?;
	query("SET SESSION sql_mode='STRICT_ALL_TABLES,NO_ENGINE_SUBSTITUTION'")
		.execute(&mut *c)
		.await?;
	Ok(c)
}

pub(super) async fn prepare(d: &Database) -> Result<()> {
	let backend = d.backend.ok_or("missing adapter")?;
	let mut admin = connect(d, "").await?;
	let v: String = query_scalar("SELECT VERSION()").fetch_one(&mut *admin).await?;
	match backend {
		Backend::Mariadb if v.contains("MariaDB") => (),
		Backend::Mysql if v.starts_with("8.4.") && !v.contains("MariaDB") => (),
		_ => return Err("expected MariaDB or MySQL 8.4 for the selected adapter".into()),
	}
	for (name, scope) in [(&d.catalog, "catalog"), (&d.state, "state")] {
		let charset = collation(backend);
		let ddl = format!("CREATE DATABASE IF NOT EXISTS `{name}` CHARACTER SET utf8mb4 COLLATE {charset}");
		query(sqlx::AssertSqlSafe(ddl)).execute(&mut *admin).await?;
		let mut c = connect(d, name).await?;
		let locked: Option<i64> = query_scalar("SELECT GET_LOCK(SHA2(database(),256),3)")
			.fetch_one(&mut *c)
			.await?;
		if locked != Some(1) {
			return Err("database setup busy".into());
		}
		schema::install(&mut c, scope, backend).await?;
		c.close().await?;
	}
	admin.close().await
}
