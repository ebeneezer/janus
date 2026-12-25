// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Session, Value};
use crate::janus_hive::portable::drafts;

impl Session {
	/// Load the last draft for one device.
	pub(super) async fn draft(&mut self, h: &str, d: &str) -> Result<Value> {
		let db = match self {
			Self::Portable(db) => return drafts::load(db, h, d).await,
			Self::Postgres(db) => db,
		};
		let row = db
			.query_opt("SELECT body FROM hive.draft WHERE server=$1 AND device=$2", &[&h, &d])
			.await?;
		Ok(row.map_or(Value::Null, |r| r.get(0)))
	}
	/// Atomically replace or clear a draft.
	pub(super) async fn save_draft(&mut self, h: &str, d: &str, b: &Value) -> Result<()> {
		let db = match self {
			Self::Portable(db) => return drafts::save(db, h, d, b).await,
			Self::Postgres(db) => db,
		};
		if b.is_null() {
			db.execute("DELETE FROM hive.draft WHERE server=$1 AND device=$2", &[&h, &d])
				.await?;
		} else {
			db.execute(
				"INSERT INTO hive.draft(server,device,body) VALUES($1,$2,$3)
 ON CONFLICT(server,device) DO UPDATE SET body=$3",
				&[&h, &d, b],
			)
			.await?;
		}
		Ok(())
	}
	/// Keep any draft written after the stale snapshot was read.
	pub(in crate::janus_hive) async fn discard(&mut self, h: &str, d: &str, b: &Value) -> Result<()> {
		match self {
			Self::Portable(db) => drafts::discard(db, h, d, b).await,
			Self::Postgres(db) => {
				db.execute(
					"DELETE FROM hive.draft WHERE server=$1 AND device=$2 AND body=$3",
					&[&h, &d, b],
				)
				.await?;
				Ok(())
			}
		}
	}
}
