// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Result,
	database::{Backend, Reader},
};
use crate::janus_definition::Item;
use std::collections::{BTreeMap, HashSet};

/// Earlier occurrences per path, original path bytes and optional modification times in nanoseconds.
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
		let (mut db, conn) = cfg.connect(tokio_postgres::NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		let tx = db
			.build_transaction()
			.isolation_level(tokio_postgres::IsolationLevel::RepeatableRead)
			.read_only(true)
			.start()
			.await?;
		let mut result = Plan::default();
		let mut paths = HashSet::new();
		for i in items {
			result.resolve(&tx, i, &mut paths).await?;
		}
		tx.commit().await?;
		Ok(result)
	}
}
mod postgres;
