// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Page, Result, Value, json};

/// Retain the archive clock's microsecond precision.
pub(super) fn stamp(us: i64) -> Result<String> {
	Ok(chrono::DateTime::from_timestamp_micros(us)
		.ok_or("invalid archive time")?
		.to_rfc3339())
}
impl Page<'_> {
	/// Archives in the selected inventory, newest first.
	pub(super) async fn archives(&self, db: &mut AnyConnection) -> Result<Vec<Value>> {
		let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
			"SELECT a.aid,a.title,a.started,a.oid
			FROM j_gen g JOIN j_archive a USING(rid,aid)
			WHERE g.rid=? AND g.generation=? ORDER BY a.started DESC,a.aid DESC LIMIT 101 OFFSET ?",
		)
		.bind(self.rid)
		.bind(self.generation)
		.bind(self.q.offset)
		.fetch_all(db)
		.await?;
		rows
			.into_iter()
			.map(|(id, name, us, origin)| Ok(json!({"id":id,"name":name,"started":stamp(us)?,"origin":origin})))
			.collect()
	}
}
