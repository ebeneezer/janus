// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Result, Value, query, query_scalar, write};

/// Read one device's pending edits.
pub(in crate::janus_hive) async fn load(db: &mut Db, h: &str, d: &str) -> Result<Value> {
	let body: Option<String> = query_scalar("SELECT body FROM js_draft WHERE server=? AND device=?")
		.bind(h)
		.bind(d)
		.fetch_optional(db)
		.await?;
	Ok(serde_json::from_str(body.as_deref().unwrap_or("null"))?)
}
/// Save or delete a complete draft.
pub(in crate::janus_hive) async fn save(db: &mut Db, h: &str, d: &str, b: &Value) -> Result<()> {
	let mut tx = write(db).await?;
	if b.is_null() {
		query("DELETE FROM js_draft WHERE server=? AND device=?")
			.bind(h)
			.bind(d)
			.execute(&mut *tx)
			.await?;
	} else {
		query("REPLACE INTO js_draft(server,device,body) VALUES(?,?,?)")
			.bind(h)
			.bind(d)
			.bind(b.to_string())
			.execute(&mut *tx)
			.await?;
	}
	Ok(tx.commit().await?)
}
/// Delete the exact version previously returned by load.
pub(in crate::janus_hive) async fn discard(db: &mut Db, h: &str, d: &str, b: &Value) -> Result<()> {
	let mut tx = write(db).await?;
	query("DELETE FROM js_draft WHERE server=? AND device=? AND body=?")
		.bind(h)
		.bind(d)
		.bind(b.to_string())
		.execute(&mut *tx)
		.await?;
	Ok(tx.commit().await?)
}
