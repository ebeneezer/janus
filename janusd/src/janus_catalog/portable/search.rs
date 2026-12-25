// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Page, Query, Result, Value, node};

impl Page<'_> {
	/// Select occurrences before looking up only the page's current nodes.
	pub(super) async fn search(&self, db: &mut AnyConnection) -> Result<Vec<Value>> {
		let ordered = self.q.criteria.as_ref().is_some_and(|c| c.archive_only());
		let mut sql = Query::new(node::SELECT);
		sql.push(if ordered {
			"JOIN (SELECT e.fid,e.ordinal"
		} else {
			"JOIN (SELECT DISTINCT e.fid"
		});
		self.scope(&mut sql)?;
		if self.q.criteria.is_none() {
			sql.push(" AND ");
			self.matched(&mut sql);
		}
		sql.push(if ordered {
			" ORDER BY e.ordinal"
		} else {
			" ORDER BY e.fid"
		})
		.push(" LIMIT 101 OFFSET ")
		.push_bind(self.q.offset)
		.push(") hits ON hits.fid=f.fid ORDER BY ")
		.push(if ordered { "hits.ordinal" } else { "hits.fid" });
		node::read(db, sql).await
	}
}
