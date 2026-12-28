// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Request, Result};
use serde_json::{Value, json};
use tokio_postgres::Transaction;

#[async_trait::async_trait]
pub(super) trait Catalog: Send + Sync {
	async fn page(&self, q: &Request) -> Result<Value>;
}

pub(super) async fn execute(db: &Transaction<'_>, q: &Request) -> Result<Value> {
	if matches!(q.view, super::View::Repositories) {
		return Ok(db.query_one(include_str!("summary.sql"), &[]).await?.get(0));
	}
	let row=db.query_one(
  "select repo_id,generation_id::text from janus_browse.snapshot s join catalog.repository r using(repo_id,borg_id,name) join catalog.catalog_generation g using(repo_id,manifest_id,generation_id) where name=$1",
  &[&q.repo]).await?;
	let generation: String = row.get(1);
	if !q.generation.is_empty() && q.generation != generation {
		return Err("catalog changed".into());
	}
	let repo: i32 = row.get(0);
	let args =
		json!({"origin":q.origin,"path":q.path,"file":q.file,"criteria":q.criteria,"filter":q.filter,"offset":q.offset});
	let stmt = super::statements::select(q)?;
	let rows = db.query(stmt.as_str(), &[&repo, &args]).await?;
	let more = rows.len() > 100;
	let items = rows.into_iter().take(100).map(|row| row.get(0)).collect();
	Ok(response(items, more, generation))
}

/// Move the visible rows into the response without copying their JSON trees.
pub(super) fn response(items: Vec<Value>, more: bool, generation: String) -> Value {
	Value::Object(serde_json::Map::from_iter([
		("items".into(), Value::Array(items)),
		("more".into(), Value::Bool(more)),
		("generation".into(), Value::String(generation)),
	]))
}
