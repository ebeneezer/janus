// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Page, Query, Result, Value, node};

impl Page<'_> {
	/// Flatten the origin level when only one source is present.
	pub(super) async fn directory(&self, db: &mut AnyConnection) -> Result<Vec<Value>> {
		let mut origin = i64::from(self.q.origin);
		if origin == 0 {
			let ids: Vec<i64> = sqlx::query_scalar(
				"SELECT o.oid FROM j_origin o
				WHERE o.rid=? AND EXISTS (SELECT 1 FROM j_gen g JOIN j_archive a USING(rid,aid)
				WHERE g.rid=o.rid AND g.generation=? AND a.oid=o.oid) LIMIT 2",
			)
			.bind(self.rid)
			.bind(self.generation)
			.fetch_all(&mut *db)
			.await?;
			match ids.as_slice() {
				[] => return Ok(Vec::new()),
				[id] => origin = *id,
				_ => (),
			}
		}
		let mut sql = Query::new(node::SELECT);
		sql.push("WHERE o.rid=").push_bind(self.rid);
		if origin == 0 {
			sql.push(" AND f.pid IS NULL ORDER BY o.host,f.oid");
		} else {
			sql.push(" AND f.oid=")
				.push_bind(origin)
				.push(" AND f.path<>'' AND f.parent=")
				.push_bind(&self.q.path)
				.push(" ORDER BY n.folder DESC,f.label,f.fid");
		}
		sql.push(" LIMIT 101 OFFSET ").push_bind(self.q.offset);
		node::read(db, sql).await
	}
}
