// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn ready(c: &mut Db, scope: &str, defs: &[String]) -> Result<bool> {
	let tables: Vec<String> = if scope == "local" {
		query_scalar(
			"SELECT name FROM sqlite_master WHERE type IN ('table','view','trigger') AND name NOT GLOB 'sqlite_*'",
		)
		.fetch_all(&mut *c)
		.await?
	} else {
		query_scalar("SELECT CASE WHEN ENGINE='InnoDB' THEN TABLE_NAME ELSE 'foreign object' END FROM information_schema.TABLES WHERE TABLE_SCHEMA=database() UNION ALL SELECT TRIGGER_NAME FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA=database()")
			.fetch_all(&mut *c)
			.await?
	};
	if tables.is_empty() {
		let mut ddl =
			"CREATE TABLE j_meta(id BIGINT PRIMARY KEY, kind VARCHAR(32) NOT NULL, rev BIGINT NOT NULL)".to_string();
		if scope != "local" {
			ddl.push_str(" ENGINE=InnoDB");
		}
		query(sqlx::AssertSqlSafe(ddl)).execute(&mut *c).await?;
		query("INSERT INTO j_meta VALUES(1,?,0)").bind(scope).execute(c).await?;
		return Ok(false);
	}
	if tables
		.iter()
		.any(|name| name != "j_meta" && !defs.iter().any(|s| s.split_whitespace().nth(5) == Some(name.as_str())))
	{
		return Err("foreign database objects".into());
	}
	let rev: i64 = query_scalar("SELECT rev FROM j_meta WHERE id=1 AND kind=?")
		.bind(scope)
		.fetch_one(&mut *c)
		.await?;
	match rev {
		0 => Ok(false),
		1 if tables.len() == defs.len() + 1 => {
			query_scalar::<_, i64>("SELECT n FROM j_lock WHERE id=1")
				.fetch_one(c)
				.await?;
			Ok(true)
		}
		_ => Err("incomplete or unsupported Janus schema".into()),
	}
}
