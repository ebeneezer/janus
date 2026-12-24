// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use crate::janus_definition::Item;
use std::collections::{BTreeMap, HashSet};

/// Archive ordinals, original path bytes and optional modification times in nanoseconds.
pub(super) type Rows = Vec<(i64, Vec<u8>, Option<i64>)>;

#[derive(Default)]
pub(crate) struct Plan {
	pub groups: BTreeMap<(String, String), Rows>,
	pub bytes: u64,
	pub count: usize,
}

impl super::database::Postgres {
	pub(crate) async fn plan(&self, items: &[Item]) -> Result<Plan> {
		let (db, conn) = self.cfg.connect(tokio_postgres::NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		let mut result = Plan::default();
		let mut paths = HashSet::new();
		for i in items {
			let (hash, ordinal) = i
				.version
				.as_ref()
				.map_or(("", 0), |v| (v.archive.as_str(), v.ordinal as i64));
			let params: &[&(dyn tokio_postgres::types::ToSql + Sync)] = &[
				&i.repo,
				&i.generation,
				&i.origin,
				&i.path,
				&i.folder,
				&i.file,
				&hash,
				&ordinal,
			];
			let mut rows = db.query(include_str!("plan.sql"), params).await?;
			if rows.is_empty()
				&& db
					.query_one("select to_regclass('janus_browse.retained') is not null", &[])
					.await?
					.get(0)
			{
				rows = db.query(include_str!("pinned.sql"), params).await?;
			}
			if rows.is_empty() || rows.len() + result.count > 250000 {
				return Err("snapshot unavailable or selection too large".into());
			}
			for r in rows {
				let path: Vec<u8> = r.get(2);
				if !paths.insert(path.clone()) {
					return Err("overlapping paths".into());
				}
				result.count += 1;
				result.bytes = result
					.bytes
					.checked_add(u64::try_from(r.get::<_, i64>(3))?)
					.ok_or("size overflow")?;
				result
					.groups
					.entry((i.repo.clone(), r.get(0)))
					.or_default()
					.push((r.get(1), path, r.get(4)));
			}
		}
		Ok(result)
	}
}
