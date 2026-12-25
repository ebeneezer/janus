// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Key, Result, Value, json, query, write};
impl Key<'_> {
	/// Compare both revision and prior run state, leaving the potentially large body untouched.
	pub(in crate::janus_hive) async fn run(&self, db: &mut Db, r: i64, before: Value, after: Value) -> Result<Value> {
		let mut tx = write(db).await?;
		let mut h = self.header(&mut tx).await?;
		if h["revision"] != r
			|| h["run"] != before
			|| h["disabled"] == true
			|| !matches!(h["kind"].as_str(), Some("backup" | "restore"))
		{
			return Ok(json!(false));
		}
		let running = i64::from(after["state"] == "running");
		let mut completed = 0;
		if after["state"] == "complete" {
			let now = chrono::Utc::now().timestamp_millis();
			h["completed_ms"] = json!(now);
			if after["due"].is_null() && h["interval_minutes"].is_null() && h["calendar"].is_null() {
				completed = now;
			}
		} else {
			h.as_object_mut().ok_or("invalid header")?.remove("completed_ms");
		}
		h["run"] = after;
		query("UPDATE js_task SET header=?,running=?,completed=? WHERE server=? AND device=? AND id=?")
			.bind(h.to_string())
			.bind(running)
			.bind(completed)
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.execute(&mut *tx)
			.await?;
		tx.commit().await?;
		Ok(json!(true))
	}
}
