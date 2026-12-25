// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Page, Query, Result, Value, archive::stamp, json};
use sqlx::{Row, any::AnyRow};

impl Page<'_> {
	/// Occurrences ordered by match status and archive time.
	pub(super) async fn history(&self, db: &mut AnyConnection) -> Result<Vec<Value>> {
		let mut sql = Query::new(
			"SELECT e.aid,a.title,a.started,e.ordinal,e.bytes,e.mode,
			e.uname,e.gname,e.uid,e.gid,e.mtime,CAST(",
		);
		if self.q.filter.is_empty() {
			sql.push("1");
		} else {
			self.matched(&mut sql);
		}
		sql.push(" AS SIGNED) AS matched");
		self.scope(&mut sql)?;
		sql.push(" AND e.fid=")
			.push_bind(i64::from(self.q.file))
			.push(" ORDER BY matched DESC,a.started DESC,e.aid DESC,e.ordinal DESC LIMIT 101 OFFSET ")
			.push_bind(self.q.offset);
		sql.build().fetch_all(db).await?.iter().map(item).collect()
	}
}
fn item(r: &AnyRow) -> Result<Value> {
	let text = |i: usize| r.try_get::<Option<String>, _>(i);
	let num = |i: usize| r.try_get::<i64, _>(i);
	let decimal = |i: usize| r.try_get::<Option<i64>, _>(i).map(|n| n.map(|v| v.to_string()));
	let mode = r.try_get::<Option<i64>, _>(5)?.map(|v| format!("{:04o}", v & 0o7777));
	Ok(json!({"archive":text(0)?,"name":text(1)?,"started":stamp(num(2)?)?,
	"ordinal":num(3)?,"size":decimal(4)?,"mode":mode,"user":text(6)?,"group":text(7)?,
	"uid":decimal(8)?,"gid":decimal(9)?,"mtime":decimal(10)?,"matched":num(11)?!=0}))
}
