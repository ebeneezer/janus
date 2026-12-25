// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Key, Result, Value, json, query, write};
impl Key<'_> {
	/// Change the revision and both disabled flags, retaining the original schedule.
	pub(in crate::janus_hive) async fn toggle(&self, db: &mut Db, r: i64, disabled: bool) -> Result<Value> {
		let mut tx = write(db).await?;
		let mut h = self.header(&mut tx).await?;
		if h["revision"] != r || h["run"]["state"] == "running" {
			return Ok(json!(false));
		}
		let mut body = self.open(&mut tx).await?;
		h["revision"] = json!(r.checked_add(1).ok_or("revision overflow")?);
		h["disabled"] = json!(disabled);
		body["disabled"] = json!(disabled);
		query("UPDATE js_task SET header=?,body=? WHERE server=? AND device=? AND id=?")
			.bind(h.to_string())
			.bind(body.to_string())
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.execute(&mut *tx)
			.await?;
		tx.commit().await?;
		Ok(json!(true))
	}
	/// Reject stale revisions and keep running tasks intact.
	pub(in crate::janus_hive) async fn remove(&self, db: &mut Db, r: Option<i64>) -> Result<Value> {
		let mut tx = write(db).await?;
		let h = self.header(&mut tx).await?;
		if h["run"]["state"] == "running" || r.is_some_and(|v| h["revision"] != v) {
			return Ok(json!(r.is_none()));
		}
		query("DELETE FROM js_task WHERE server=? AND device=? AND id=?")
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.execute(&mut *tx)
			.await?;
		tx.commit().await?;
		Ok(json!(true))
	}
}
