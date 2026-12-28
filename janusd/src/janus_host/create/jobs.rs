// SPDX-License-Identifier: GPL-3.0-or-later
//! One server job at a time. Stop on configuration drift.
use super::{Result, Server, operation, scope};
use serde_json::{Value, json};
pub(in crate::janus_host) static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub(super) async fn run(c: &Server, compact: bool, manual: bool) -> Result<Value> {
	scope::verify(c, true)?;
	let two = c.borg_version.as_deref() == Some("2");
	let mut report = json!({});
	let mut failed = false;
	for (name, path) in &c.repositories {
		if Server::load().ok().as_ref() != Some(c) {
			return Err("Configuration changed.");
		}
		let protected = scope::protected(path, two, &c.repository_ids[name])?;
		let result = if compact && protected {
			json!({"status":"Skipped (append-only)"})
		} else {
			match operation::execute(c, path, two, compact, manual).await {
				Ok(()) => json!({"status":"Completed"}),
				Err(e) => {
					failed = true;
					tracing::warn!(repo=%name,reason=e,"maintenance deferred");
					json!({"status":e})
				}
			}
		};
		if !compact {
			crate::janus_index::changed(name);
		}
		tracing::info!(repo=%name,compact,%result,"repository maintenance");
		report[name] = result;
	}
	Ok(json!({"failed":failed,"repositories":report,"time":chrono::Utc::now().timestamp()}))
}
