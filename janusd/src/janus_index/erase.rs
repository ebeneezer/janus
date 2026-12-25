// SPDX-License-Identifier: GPL-3.0-or-later
//! Hold the catalog writer lock until the server has applied the new inventory.
use super::{Client, Result, portable, store};
use crate::{
	configuration::Database,
	janus_database::portable::{Area, open},
};
use tokio::sync::MutexGuard;

enum Backend {
	Postgres(Client),
	Portable(crate::janus_database::portable::Lease),
}
pub(crate) enum Removal<'a> {
	Postgres(tokio_postgres::Transaction<'a>),
	Portable(sqlx::Transaction<'a, sqlx::Any>),
}
impl Removal<'_> {
	pub(crate) async fn commit(self) -> Result<()> {
		match self {
			Self::Postgres(tx) => tx.commit().await?,
			Self::Portable(tx) => tx.commit().await?,
		}
		Ok(())
	}
}
pub(crate) struct Writer {
	db: Backend,
	guard: MutexGuard<'static, ()>,
}
impl Writer {
	pub(crate) async fn open(cfg: &Database) -> Result<Self> {
		let guard = tokio::time::timeout(std::time::Duration::from_secs(2), super::WRITER.lock()).await?;
		let db = if cfg.portable() {
			Backend::Portable(open(cfg, Area::Catalog).await?)
		} else {
			Backend::Postgres(store::connect(cfg).await?)
		};
		Ok(Self { db, guard })
	}
	pub(crate) fn release(self) {
		drop(self.guard);
	}
	pub(crate) async fn prepare(&mut self, name: &str, id: &str) -> Result<Removal<'_>> {
		match &mut self.db {
			Backend::Postgres(db) => {
				let tx = db.transaction().await?;
				tx.batch_execute("SET LOCAL lock_timeout='3s'; SET LOCAL statement_timeout='35s'")
					.await?;
				tx.query_one("SELECT catalog.erase_managed($1,decode($2,'hex'))", &[&name, &id])
					.await?;
				Ok(Removal::Postgres(tx))
			}
			Backend::Portable(db) => Ok(Removal::Portable(portable::clear(db, name, id).await?)),
		}
	}
}
