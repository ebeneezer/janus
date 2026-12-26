// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Area, Call, Result, Row, Server, Value, json, open, preferences, query, state};
use crate::janus_hive::{Layout, backend::Backend, maintenance, portable_idle, referenced};
mod drafts;
mod edits;
mod jobs;
mod pending;
mod profiles;
mod restore;
mod runs;

const DEVICE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ID: &str = "0123456789abcdef0123456789abcdef";

async fn call(store: &Backend, op: Call) -> Result<Value> {
	store.open().await?.handle(store, DEVICE, op).await
}
async fn list(s: &Backend) -> Result<Value> {
	call(s, Call::Definitions { after: String::new() }).await
}
fn save(s: &Backend, revision: Option<i64>, activate: bool) -> Call {
	let task = json!({"schema_version":1,"server":s.name,"name":"O'Brien — Köln",
	"action":{"kind":"backup","repo":"home","paths":["/tmp/ß"]}});
	Call::Save {
		id: ID.into(),
		task: serde_json::from_value(task).unwrap(),
		activate,
		revision,
	}
}
fn run(revision: i64, before: Value, after: Value) -> Call {
	Call::Run {
		id: ID.into(),
		revision,
		before,
		after,
	}
}

#[tokio::test]
async fn state_contract() -> Result<()> {
	for (guard, cfg) in crate::janus_database::test::settings().await {
		let store = Backend::new(&cfg)?;
		profiles::check(&store, &cfg).await?;
		jobs::check(&cfg).await?;
		runs::check(&store, &cfg).await?;
		pending::check(&store, &cfg).await?;
		edits::check(&store, &cfg).await?;
		restore::check(&store, &cfg).await?;
		drafts::check(&store, &cfg).await?;
		drop(guard);
	}
	crate::janus_database::test::drain().await;
	Ok(())
}
