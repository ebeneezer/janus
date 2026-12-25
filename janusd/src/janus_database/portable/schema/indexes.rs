// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// DDL can commit before the next statement. Resume an interrupted bootstrap
/// under the per-database setup lock, including on MySQL without IF NOT EXISTS.
pub(super) async fn create(c: &mut Db, backend: Backend) -> Result<()> {
	for index in catalog::INDEXES {
		let sql = match backend {
			Backend::Mysql => {
				let (name, table) = index.split_once(" ON ").ok_or("missing index target")?;
				let (table, _) = table.split_once('(').ok_or("missing index columns")?;
				let present: i64 = query_scalar(
					"SELECT COUNT(*) FROM information_schema.statistics
 WHERE table_schema=database() AND table_name=? AND index_name=?",
				)
				.bind(table)
				.bind(name)
				.fetch_one(&mut *c)
				.await?;
				if present > 0 {
					continue;
				}
				format!("CREATE INDEX {index}")
			}
			Backend::Sqlite => format!("CREATE INDEX IF NOT EXISTS {}", index.replace("parent(160)", "parent")),
			_ => format!("CREATE INDEX IF NOT EXISTS {index}"),
		};
		query(sqlx::AssertSqlSafe(sql)).execute(&mut *c).await?;
	}
	Ok(())
}
