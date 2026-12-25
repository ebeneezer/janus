// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, Value, json, query, query_as, state, write};

/// A manual job may precede the first schedule check.
pub(in crate::janus_hive) async fn save(c: &Server, job: &str, data: Value) -> Result<()> {
	let mut db = state(&c.database).await?;
	let mut tx = write(&mut db).await?;
	let (span, due): (i64, i64) = query_as("SELECT span,due FROM js_maintenance WHERE server=? AND job=?")
		.bind(&c.name)
		.bind(job)
		.fetch_optional(&mut *tx)
		.await?
		.unwrap_or_default();
	query("REPLACE INTO js_maintenance(server,job,span,due,report) VALUES(?,?,?,?,?)")
		.bind(&c.name)
		.bind(job)
		.bind(span)
		.bind(due)
		.bind(data.to_string())
		.execute(&mut *tx)
		.await?;
	Ok(tx.commit().await?)
}
/// Load the active deadlines and last results on this server.
pub(in crate::janus_hive) async fn read(c: &Server) -> Result<Value> {
	let mut db = state(&c.database).await?;
	let rows: Vec<(String, i64, i64, Option<String>)> =
		query_as("SELECT job,span,due,report FROM js_maintenance WHERE server=?")
			.bind(&c.name)
			.fetch_all(&mut *db)
			.await?;
	let mut v = json!({});
	for (job, span, due, report) in rows {
		let data: Value = serde_json::from_str(report.as_deref().unwrap_or("null"))?;
		v[job] = json!({"next":(span>0).then_some(due),"report":data});
	}
	Ok(v)
}
