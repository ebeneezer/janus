// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Session, Value};
use crate::janus_hive::{
	json,
	portable::tasks::{self, Key},
};

impl Session {
	/// List one page of definitions.
	pub(super) async fn headers(&mut self, h: &str, d: &str, a: &str) -> Result<Value> {
		let db = match self {
			Self::Portable(db) => return tasks::page(db, h, d, a).await,
			Self::Postgres(db) => db,
		};
		let rows = db.query(include_str!("../headers.sql"), &[&h, &d, &a]).await?;
		Ok(json!(rows.iter().map(|r| r.get::<_, Value>(0)).collect::<Vec<_>>()))
	}
	/// Open the saved definition body.
	pub(in crate::janus_hive) async fn task(&mut self, h: &str, d: &str, id: &str) -> Result<Value> {
		let db = match self {
			Self::Portable(db) => return Key(h, d, id).open(db).await,
			Self::Postgres(db) => db,
		};
		let row = db
			.query_opt(
				"SELECT body FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3",
				&[&h, &d, &id],
			)
			.await?;
		Ok(row.map_or(Value::Null, |r| r.get(0)))
	}
	/// Delete only when permitted by the current run state and revision.
	pub(super) async fn remove(&mut self, h: &str, d: &str, id: &str, r: Option<i64>) -> Result<Value> {
		let db = match self {
			Self::Portable(db) => return Key(h, d, id).remove(db, r).await,
			Self::Postgres(db) => db,
		};
		let count=db.execute(
			"DELETE FROM hive.definition WHERE server=$1 AND device=$2 AND id=$3 AND header#>>'{run,state}' IS DISTINCT FROM 'running'
 AND ($4::bigint IS NULL OR COALESCE((header->>'revision')::bigint,0)=$4)",
			&[&h,&d,&id,&r],
		).await?;
		Ok(json!(count == 1 || r.is_none()))
	}
}
