// SPDX-License-Identifier: GPL-3.0-or-later
//! Persist per-server schedules and completion status on the configured backend.
use super::{Result, Value, portable::maintenance as sql};
use crate::configuration::Server;
mod postgres;

/// Claim a due job and advance its deadline in the same transaction.
pub(crate) async fn claim(c: &Server, job: &str, days: u32, now: i64) -> Result<(i64, bool)> {
	if c.database.portable() {
		sql::claim(c, job, days, now).await
	} else {
		postgres::claim(c, job, days, now).await
	}
}
/// Store the last maintenance result.
pub(crate) async fn save(c: &Server, job: &str, data: Value) -> Result<()> {
	if c.database.portable() {
		sql::save(c, job, data).await
	} else {
		postgres::save(c, job, data).await
	}
}
/// Read maintenance deadlines and reports.
pub(crate) async fn read(c: &Server) -> Result<Value> {
	if c.database.portable() {
		sql::read(c).await
	} else {
		postgres::read(c).await
	}
}
/// Delete completed one-off tasks after the retention period.
pub(crate) async fn completed(c: &Server, now: i64, cutoff: i64) -> Result<u64> {
	if c.database.portable() {
		sql::completed(c, cutoff).await
	} else {
		postgres::completed(c, now, cutoff).await
	}
}
