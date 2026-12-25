// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{Result, Value, backend::Backend};
use crate::configuration::Server;
/// Atomically advance or refresh the deadline.
pub(super) async fn claim(c: &Server, job: &str, days: u32, now: i64) -> Result<(i64, bool)> {
	let db = Backend::new(c)?.postgres().await?;
	let span = i64::from(days) * 86400;
	let next = now + span;
	let row = db
		.query_one(
			"INSERT INTO hive.maintenance AS m(server,job,span,due)
 VALUES($1,$2,$3,$4) ON CONFLICT(server,job) DO UPDATE SET
 due=CASE WHEN m.span<>$3 OR m.due<=$5 THEN $4 ELSE m.due END,
 claimed=(m.span=$3 AND $3>0 AND m.due<=$5),span=$3
 RETURNING due,claimed",
			&[&c.name, &job, &span, &next, &now],
		)
		.await?;
	Ok((row.get(0), row.get(1)))
}
/// Keep the deadline when storing the last result.
pub(super) async fn save(c: &Server, job: &str, data: Value) -> Result<()> {
	let db = Backend::new(c)?.postgres().await?;
	db.execute(
		"INSERT INTO hive.maintenance(server,job,span,due,report) VALUES($1,$2,0,0,$3)
 ON CONFLICT(server,job) DO UPDATE SET report=$3",
		&[&c.name, &job, &data],
	)
	.await?;
	Ok(())
}
/// Return all maintenance status records.
pub(super) async fn read(c: &Server) -> Result<Value> {
	let db = Backend::new(c)?.postgres().await?;
	let mut v = serde_json::json!({});
	for row in db
		.query(
			"SELECT job,span,due,report FROM hive.maintenance WHERE server=$1",
			&[&c.name],
		)
		.await?
	{
		let job: &str = row.get(0);
		let span: i64 = row.get(1);
		let due: i64 = row.get(2);
		let report: Option<Value> = row.get(3);
		v[job] = serde_json::json!({"next":(span>0).then_some(due),"report":report});
	}
	Ok(v)
}

/// Delete eligible tasks, skipping locked rows.
pub(super) async fn completed(c: &Server, now: i64, cutoff: i64) -> Result<u64> {
	let db = Backend::new(c)?.postgres().await?;
	Ok(db
		.execute(include_str!("../completed.sql"), &[&c.name, &now, &cutoff])
		.await?)
}
