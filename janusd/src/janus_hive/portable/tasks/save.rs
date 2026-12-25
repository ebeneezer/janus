// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Key, Result, Value, json, query, write};

impl Key<'_> {
	/// Save the definition and initial run atomically while holding repository leases.
	pub(in crate::janus_hive) async fn save(
		&self,
		db: &mut Db,
		mut header: Value,
		body: Value,
		rev: Option<i64>,
		activate: bool,
	) -> Result<Value> {
		let mut tx = write(db).await?;
		let old = self.header(&mut tx).await?;
		if old["run"]["state"] == "running"
			|| rev.is_some_and(|v| old["revision"] != v)
			|| activate && !old.is_null() && (rev.is_none() || old["disabled"] == true || old["kind"] != header["kind"])
		{
			return Ok(json!(false));
		}
		let prior = old["revision"].as_i64().unwrap_or_default();
		header["revision"] = json!(prior.checked_add(1).ok_or("revision overflow")?);
		query("REPLACE INTO js_task(server,device,id,header,body) VALUES(?,?,?,?,?)")
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.bind(header.to_string())
			.bind(body.to_string())
			.execute(&mut *tx)
			.await?;
		tx.commit().await?;
		Ok(json!(true))
	}
}
