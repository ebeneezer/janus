// SPDX-License-Identifier: GPL-3.0-or-later
use super::{HashSet, Item, Plan, Result};
use futures_util::{TryStreamExt, pin_mut};
use tokio_postgres::{Transaction, types::ToSql};

impl Plan {
	pub(super) async fn resolve(&mut self, tx: &Transaction<'_>, i: &Item, paths: &mut HashSet<Vec<u8>>) -> Result<()> {
		let (hash, ordinal) = match (&i.version, i.folder) {
			(None, true) => ("", 0),
			(Some(v), false) => (v.archive.as_str(), i64::try_from(v.ordinal)?),
			_ => return Err("invalid selection".into()),
		};
		let params: [&(dyn ToSql + Sync); 8] = [
			&i.repo,
			&i.generation,
			&i.origin,
			&i.path,
			&i.folder,
			&i.file,
			&hash,
			&ordinal,
		];
		let count = self.count;
		for (old, sql) in [
			(
				false,
				concat!(include_str!("../plan.sql"), include_str!("occurrences.sql")),
			),
			(
				true,
				concat!(include_str!("../pinned.sql"), include_str!("occurrences.sql")),
			),
		] {
			if old
				&& !tx
					.query_one("select to_regclass('janus_browse.retained') is not null", &[])
					.await?
					.get::<_, bool>(0)
			{
				break;
			}
			let rows = tx.query_raw(sql, params).await?;
			pin_mut!(rows);
			while let Some(r) = rows.try_next().await? {
				self.push(
					paths,
					&i.repo,
					(
						r.try_get(0)?,
						r.try_get(1)?,
						r.try_get(2)?,
						r.try_get(3)?,
						r.try_get(4)?,
					),
				)?;
			}
			if count != self.count {
				return Ok(());
			}
		}
		Err("snapshot unavailable".into())
	}
}
