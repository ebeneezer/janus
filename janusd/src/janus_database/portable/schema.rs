// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuse foreign schemas or missing tables after publication.
use super::*;
mod indexes;
mod inspect;
pub(super) async fn install(c: &mut Db, scope: &str, backend: Backend) -> Result<()> {
	let sqlite = backend == Backend::Sqlite;
	let mut defs = vec!["CREATE TABLE IF NOT EXISTS j_lock (id BIGINT PRIMARY KEY,n BIGINT NOT NULL)".to_string()];
	if scope != "state" {
		defs.extend(
			catalog::TABLES
				.iter()
				.map(|s| format!("CREATE TABLE IF NOT EXISTS {s}")),
		);
	}
	if scope != "catalog" {
		defs.extend(crate::janus_hive::STATE_DDL.iter().map(|s| s.to_string()));
	}
	if inspect::ready(c, scope, &defs).await? {
		return Ok(());
	}
	for mut ddl in defs {
		if sqlite {
			ddl = ddl
				.replace("LONGTEXT", "TEXT")
				.replace("LONGBLOB", "BLOB")
				.replace("BINARY(32)", "BLOB");
		} else {
			ddl.push_str(" ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=");
			ddl.push_str(collation(backend));
		}
		query(sqlx::AssertSqlSafe(ddl)).execute(&mut *c).await?;
	}
	if scope != "state" {
		indexes::create(c, backend).await?;
	}
	let n: i64 = query_scalar("SELECT COUNT(*) FROM j_lock WHERE id=1")
		.fetch_one(&mut *c)
		.await?;
	if n == 0 {
		query("INSERT INTO j_lock(id,n) VALUES(1,0)").execute(&mut *c).await?;
	}
	query("UPDATE j_meta SET rev=1 WHERE id=1").execute(c).await?;
	Ok(())
}
pub(super) fn collation(b: Backend) -> &'static str {
	if b == Backend::Mysql {
		"utf8mb4_0900_bin"
	} else {
		"utf8mb4_nopad_bin"
	}
}
