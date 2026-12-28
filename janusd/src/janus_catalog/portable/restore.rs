// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{plan::Plan, plan_rows::Occurrence};
use super::{Area, Connection, Database, Result, open};
use crate::janus_definition::Item;
use futures_util::TryStreamExt;
use std::collections::HashSet;

/// Stream only pinned occurrences under a single consistent snapshot.
pub(in crate::janus_catalog) async fn plan(d: &Database, items: &[Item]) -> Result<Plan> {
	let mut db = open(d, Area::Catalog).await?;
	let mut tx = db.begin().await?;
	let mut paths = HashSet::new();
	let mut plan = Plan::default();
	for i in items {
		let sql = if i.folder {
			concat!(include_str!("pins.sql"), include_str!("folder.sql"))
		} else {
			concat!(include_str!("pins.sql"), include_str!("file.sql"))
		};
		let q = sqlx::query_as::<_, links::Row>(sql)
			.bind(&i.repo)
			.bind(i.generation.parse::<i64>()?)
			.bind(i64::from(i.origin));
		let count = plan.count;
		let q = match (&i.version, i.folder) {
			(None, true) => q
				.bind(i64::from(i.path.is_empty()))
				.bind(&i.path)
				.bind(format!("{}/", i.path))
				.bind(250001 - count as i64),
			(Some(v), false) => q
				.bind(&i.path)
				.bind(i.file.ok_or("missing file")?)
				.bind(v.archive.to_ascii_lowercase())
				.bind(i64::try_from(v.ordinal)?),
			_ => return Err("invalid selection".into()),
		};
		let mut links = Vec::new();
		let mut rows = q.fetch(&mut *tx);
		while let Some((a, s, p, b, t, meta, rid, ordinal)) = rows.try_next().await? {
			let row = (a, s, p, b, t);
			if let Some(meta) = meta {
				links.push(links::Link {
					row,
					path: links::original(&meta)?,
					rid,
					ordinal,
				});
			} else {
				plan.push(&mut paths, &i.repo, row)?;
			}
		}
		drop(rows);
		links::resolve(&mut links, &mut tx, i, &mut plan, &mut paths).await?;
		if count == plan.count {
			return Err("snapshot unavailable".into());
		}
	}
	tx.commit().await?;
	Ok(plan)
}
mod links;
