// SPDX-License-Identifier: GPL-3.0-or-later
//! Hold the catalog writer lock until the server has applied the new inventory.
use super::{Client, Result, store};
use crate::configuration::Database;
use tokio::sync::MutexGuard;

pub(crate) struct Writer {
	db: Client,
	guard: MutexGuard<'static, ()>,
}
impl Writer {
	pub(crate) async fn open(cfg: &Database) -> Result<Self> {
		let guard = tokio::time::timeout(std::time::Duration::from_secs(2), super::WRITER.lock()).await?;
		Ok(Self {
			db: store::connect(cfg).await?,
			guard,
		})
	}
	pub(crate) fn release(self) {
		drop(self.guard);
	}
	pub(crate) async fn prepare(&mut self, name: &str, id: &str) -> Result<tokio_postgres::Transaction<'_>> {
		let tx = self.db.transaction().await?;
		tx.batch_execute("SET LOCAL lock_timeout='3s'; SET LOCAL statement_timeout='35s'")
			.await?;
		tx.query_one("SELECT catalog.erase_managed($1,decode($2,'hex'))", &[&name, &id])
			.await?;
		Ok(tx)
	}
}
