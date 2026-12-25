// SPDX-License-Identifier: GPL-3.0-or-later
//! Refuse foreign schemas or missing tables after publication.
use super::*;
mod inspect;
pub(super) async fn install(c: &mut Db, scope: &str) -> Result<()> {
	let sqlite = scope == "local";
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
			ddl.push_str(" ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_nopad_bin");
		}
		query(sqlx::AssertSqlSafe(ddl)).execute(&mut *c).await?;
	}
	if scope != "state" {
		for index in catalog::INDEXES {
			let mut sql = format!("CREATE INDEX IF NOT EXISTS {index}");
			if sqlite {
				sql = sql.replace("parent(160)", "parent");
			}
			query(sqlx::AssertSqlSafe(sql)).execute(&mut *c).await?;
		}
	}
	query("INSERT INTO j_lock(id,n) SELECT 1,0 WHERE NOT EXISTS(SELECT 1 FROM j_lock WHERE id=1)")
		.execute(&mut *c)
		.await?;
	query("UPDATE j_meta SET rev=1 WHERE id=1").execute(c).await?;
	Ok(())
}
