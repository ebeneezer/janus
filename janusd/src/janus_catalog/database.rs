// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Request, Result, generation, portable,
	query::{self, Catalog},
};
use crate::configuration::{Database, Server};
use std::time::Duration;
use tokio::{sync::Semaphore, time::timeout};
use tokio_postgres::{Config, NoTls};

/// Resolve the configured database once per server.
pub(super) enum Backend {
	Postgres(Config),
	Portable(Database),
}
/// Independent limits for browsing and full-text scans.
pub(super) struct Reader {
	pub(super) backend: Backend,
	reads: Semaphore,
	searches: Semaphore,
}
impl Reader {
	/// Route browsing and restore to the same server database.
	pub(super) fn new(c: &Server) -> Result<Self> {
		let backend = if c.database.portable() {
			Backend::Portable(c.database.clone())
		} else {
			Backend::Postgres(generation::reader(c)?)
		};
		Ok(Self {
			backend,
			reads: Semaphore::new(4),
			searches: Semaphore::new(1),
		})
	}
}

#[async_trait::async_trait]
impl Catalog for Reader {
	async fn page(&self, q: &Request) -> Result<serde_json::Value> {
		let limit = if matches!(q.view, super::View::Search) {
			&self.searches
		} else {
			&self.reads
		};
		let permit = timeout(Duration::from_secs(5), limit.acquire()).await??;
		let cfg = match &self.backend {
			Backend::Portable(d) => return timeout(Duration::from_secs(50), portable::page(d, q)).await?,
			Backend::Postgres(cfg) => cfg,
		};
		let (mut db, conn) = cfg.connect(NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		let tx = db
			.build_transaction()
			.isolation_level(tokio_postgres::IsolationLevel::RepeatableRead)
			.read_only(true)
			.start()
			.await?;
		let res = query::execute(&tx, q).await;
		tx.commit().await?;
		drop(permit);
		res
	}
}
