// SPDX-License-Identifier: GPL-3.0-or-later
//! SQLite, MariaDB and MySQL share bound relational writes and atomic publication.
use super::{CatalogStore, Inventory, Path, Result, Source, Stage, Telemetry, Value, clock, encode, json, source};
use crate::janus_database::portable::{Area, display, open, project};
use sqlx::{Any, AnyConnection as Db, Connection, QueryBuilder, Transaction, query, query_as, query_scalar};
use std::collections::HashSet;
mod archive;
mod batch;
mod decode;
mod entry;
mod erase;
#[cfg(test)]
pub(super) mod fixture;
mod paths;
mod publish;
mod repo;
#[cfg(test)]
mod retry;
mod store;
#[cfg(test)]
mod tests;
pub(super) use erase::clear;
use repo::Repo;
pub(super) struct Portable<'a>(pub &'a crate::configuration::Database);
type Tx<'a> = Transaction<'a, Any>;

async fn write<T>(db: &mut Db, action: impl AsyncFnOnce(&mut Db) -> Result<T>) -> Result<T> {
	let (tx, value) = prepare(db, action).await?;
	tx.commit().await?;
	Ok(value)
}

// Erasure keeps the successful transaction open until the settings change is installed.
async fn prepare<T>(db: &mut Db, action: impl AsyncFnOnce(&mut Db) -> Result<T>) -> Result<(Tx<'_>, T)> {
	let mut tx = db.begin().await?;
	let result = async {
		query("UPDATE j_lock SET n=n WHERE id=1").execute(&mut *tx).await?;
		query_scalar::<_, i64>("SELECT n FROM j_lock WHERE id=1")
			.fetch_one(&mut *tx)
			.await?;
		action(&mut tx).await
	}
	.await;
	match result {
		Ok(value) => Ok((tx, value)),
		Err(error) => {
			// MySQL only queues a rollback on drop, retaining the lock on idle connections.
			tx.rollback().await?;
			Err(error)
		}
	}
}
