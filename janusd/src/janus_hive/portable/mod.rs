// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared SQL statements for the additional adapters. Every mutation takes the state lock first.
use super::{Call, Result, Row, Value, json};
use crate::{
	configuration::{Database, Server},
	janus_database::portable::{Area, Lease, open},
};
use sqlx::{AnyConnection as Db, Connection, query, query_as, query_scalar};
mod checks;
pub(super) mod drafts;
pub(super) mod maintenance;
pub(super) mod preferences;
mod schema;
pub(super) mod sweep;
pub(super) mod tasks;
pub(crate) use checks::portable_idle;
pub(super) use checks::referenced;
pub(crate) use schema::STATE_DDL;

/// Open a connection to the administrative store.
pub(super) async fn state(d: &Database) -> Result<Lease> {
	open(d, Area::State).await
}
async fn write(db: &mut Db) -> Result<sqlx::Transaction<'_, sqlx::Any>> {
	let mut tx = db.begin().await?;
	let lock = query("UPDATE j_lock SET n=n WHERE id=1").execute(&mut *tx).await?;
	if lock.rows_affected() != 1 {
		return Err("missing state lock".into());
	}
	Ok(tx)
}

#[cfg(test)]
mod tests;
