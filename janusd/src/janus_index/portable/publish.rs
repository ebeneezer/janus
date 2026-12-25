// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Repo {
	pub async fn publish(&self, db: &mut Db, head: &Inventory, check: impl FnOnce() -> Result<()>) -> Result<i64> {
		write(db, async |db| {
			query("UPDATE j_lock SET n=n+1 WHERE id=1").execute(&mut *db).await?;
			let next: i64 = query_scalar("SELECT n FROM j_lock WHERE id=1")
				.fetch_one(&mut *db)
				.await?;
			let n = query(
				"UPDATE j_repo SET manifest=?,generation=? WHERE rid=? AND name=? \
			 AND borg=? AND generation=? AND coalesce(manifest,'')=?",
			)
			.bind(&head.1)
			.bind(next)
			.bind(self.rid)
			.bind(&self.name)
			.bind(&head.0)
			.bind(self.generation)
			.bind(&self.manifest)
			.execute(&mut *db)
			.await?
			.rows_affected();
			if n != 1 {
				return Err("writer busy".into());
			}
			for ids in head.2.chunks(512) {
				let mut q = QueryBuilder::<Any>::new("INSERT INTO j_gen(rid,generation,aid) SELECT rid,");
				q.push_bind(next)
					.push(",aid FROM j_archive WHERE rid=")
					.push_bind(self.rid)
					.push(" AND aid IN (");
				let mut list = q.separated(",");
				for aid in ids {
					list.push_bind(aid);
				}
				q.push(")");
				if q.build().execute(&mut *db).await?.rows_affected() != ids.len() as u64 {
					return Err("inventory mismatch".into());
				}
			}
			let removed = query_scalar(
				"SELECT count(*) FROM j_gen a WHERE a.rid=? AND a.generation=? \
			 AND NOT EXISTS (SELECT 1 FROM j_gen b WHERE b.rid=a.rid AND b.generation=? AND b.aid=a.aid)",
			)
			.bind(self.rid)
			.bind(self.generation)
			.bind(next)
			.fetch_one(&mut *db)
			.await?;
			project(db, self.rid).await?;
			check()?;
			Ok(removed)
		})
		.await
	}
}
