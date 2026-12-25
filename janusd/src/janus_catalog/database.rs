// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Request, Result,
	query::{self, Catalog},
};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio_postgres::{Config, NoTls};

pub(super) struct Postgres {
	pub(super) cfg: Config,
	reads: Semaphore,
	searches: Semaphore,
}
impl Postgres {
	pub fn new(server: &crate::configuration::Server) -> Result<Self> {
		let mut cfg: Config = server.database.connection(&server.database.catalog)?;
		cfg.connect_timeout(Duration::from_secs(4)).application_name("janusd-reader")
   .options("-cdefault_transaction_read_only=on -cstatement_timeout=50000 -cjit=off -csearch_path=pg_catalog,janus_browse,catalog");
		Ok(Self {
			cfg,
			reads: Semaphore::new(4),
			searches: Semaphore::new(1),
		})
	}
}

#[async_trait::async_trait]
impl Catalog for Postgres {
	async fn page(&self, q: &Request) -> Result<serde_json::Value> {
		let limit = if matches!(q.view, super::View::Search) {
			&self.searches
		} else {
			&self.reads
		};
		let permit = tokio::time::timeout(Duration::from_secs(5), limit.acquire()).await??;
		let (mut db, conn) = self.cfg.connect(NoTls).await?;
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
