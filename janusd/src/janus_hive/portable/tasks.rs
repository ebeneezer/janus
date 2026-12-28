// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Result, Value, json, query, query_scalar, write};
mod edits;
mod run;
mod save;

/// Server, authenticated device and validated task ID scope each operation.
pub(in crate::janus_hive) struct Key<'a>(pub &'a str, pub &'a str, pub &'a str);
impl Key<'_> {
	async fn header(&self, db: &mut Db) -> Result<Value> {
		let text: Option<String> = query_scalar("SELECT header FROM js_task WHERE server=? AND device=? AND id=?")
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.fetch_optional(db)
			.await?;
		Ok(serde_json::from_str(text.as_deref().unwrap_or("null"))?)
	}
	/// Retrieve the original saved definition.
	pub(in crate::janus_hive) async fn open(&self, db: &mut Db) -> Result<Value> {
		let text: Option<String> = query_scalar("SELECT body FROM js_task WHERE server=? AND device=? AND id=?")
			.bind(self.0)
			.bind(self.1)
			.bind(self.2)
			.fetch_optional(db)
			.await?;
		Ok(serde_json::from_str(text.as_deref().unwrap_or("null"))?)
	}
}
/// Return headers for a single page in stable task ID order.
pub(in crate::janus_hive) async fn page(db: &mut Db, h: &str, d: &str, after: &str) -> Result<Value> {
	let rows: Vec<String> =
		query_scalar("SELECT header FROM js_task WHERE server=? AND device=? AND id>? ORDER BY id LIMIT 50")
			.bind(h)
			.bind(d)
			.bind(after)
			.fetch_all(db)
			.await?;
	Ok(Value::Array(
		rows
			.into_iter()
			.map(|s| serde_json::from_str(&s))
			.collect::<serde_json::Result<_>>()?,
	))
}
