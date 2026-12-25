// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, backend::Backend, expiry, session::Session};
mod store;
/// Validate the whole draft before persisting it or returning it to the client.
pub(super) async fn handle(db: &mut Session, store: &Backend, device: &str, op: Call) -> Result<Value> {
	let host = store.name.as_str();
	match op {
		Call::Draft => {
			let body = db.draft(host, device).await?;
			if marked(&body) && expiry::stale(&body, host, &store.versions().await?) {
				db.discard(host, device, &body).await?;
				return Ok(Value::Null);
			}
			return Ok(body);
		}
		Call::StoreDraft { body } if body.is_null() => db.save_draft(host, device, &body).await?,
		Call::StoreDraft { body }
			if body["schema_version"] == 1
				&& body["server"] == host
				&& body["marks"].is_array()
				&& body["forms"].is_array() =>
		{
			if marked(&body) && expiry::stale(&body, host, &store.versions().await?) {
				return Ok(Value::Null);
			}
			db.save_draft(host, device, &body).await?;
		}
		_ => return Err("invalid draft".into()),
	}
	Ok(Value::Null)
}
fn marked(body: &Value) -> bool {
	body["marks"].as_array().is_some_and(|v| !v.is_empty())
}
