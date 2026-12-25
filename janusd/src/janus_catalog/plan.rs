// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Result,
	database::{Backend, Reader},
};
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

impl Reader {
	/// Resolve all pins before starting a restore.
	pub(crate) async fn plan(&self, items: &[Item]) -> Result<Plan> {
		let cfg = match &self.backend {
			Backend::Postgres(cfg) => cfg,
			Backend::Portable(d) => {
				return tokio::time::timeout(std::time::Duration::from_secs(50), super::portable::plan(d, items)).await?;
			}
		};
		let (db, conn) = cfg.connect(tokio_postgres::NoTls).await?;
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
				result.push(&mut paths, &i.repo, (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4)))?;
			}
		}
		Ok(result)
	}
}
