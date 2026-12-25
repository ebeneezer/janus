// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared read adapter for SQLite, MariaDB and MySQL.
use super::{Request, Result, View};
use crate::{
	configuration::Database,
	janus_database::portable::{Area, open},
};
use serde_json::{Value, json};
use sqlx::{Any, AnyConnection, Connection, QueryBuilder};
mod archive;
mod directory;
mod filter;
mod history;
mod node;
mod restore;
mod search;
mod sizes;
mod summary;
pub(super) use sizes::sizes;
#[cfg(test)]
mod tests;
pub(super) use restore::plan;
type Query = QueryBuilder<Any>;

struct Page<'a> {
	rid: i64,
	generation: i64,
	q: &'a Request,
}

/// Read the generation and page from one snapshot.
pub(super) async fn page(d: &Database, q: &Request) -> Result<Value> {
	let mut db = open(d, Area::Catalog).await?;
	let mut tx = db.begin().await?;
	if matches!(q.view, View::Repositories) {
		let map = summary::read(&mut tx).await?;
		tx.commit().await?;
		return Ok(map);
	}
	let (rid, generation): (i64, i64) =
		sqlx::query_as("SELECT rid,generation FROM j_repo WHERE name=? AND generation>0")
			.bind(&q.repo)
			.fetch_one(&mut *tx)
			.await?;
	if !q.generation.is_empty() && q.generation != generation.to_string() {
		return Err("catalog changed".into());
	}
	let page = Page { rid, generation, q };
	let mut items = match q.view {
		View::Archives => page.archives(&mut tx).await?,
		View::Directory => page.directory(&mut tx).await?,
		View::History => page.history(&mut tx).await?,
		View::Search => page.search(&mut tx).await?,
		_ => return Err("unexpected inventory query".into()),
	};
	tx.commit().await?;
	let more = items.len() > 100;
	items.truncate(100);
	Ok(json!({"items":items,"more":more,"generation":generation.to_string()}))
}
