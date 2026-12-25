// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Db, Result, Row, Value, json, query_as, write};
mod records;
pub(in crate::janus_hive) use records::merge;
use records::{decode, get, put};

/// Fetch or update a profile with a monotonic revision.
pub(in crate::janus_hive) async fn handle(db: &mut Db, h: &str, d: &str, op: Call) -> Result<Value> {
	match op {
		Call::Replicate { after } => {
			let rows = query_as(
				"SELECT device,revision,issuer,layout FROM js_preference
 WHERE device>? ORDER BY device LIMIT 64",
			)
			.bind(after)
			.fetch_all(db)
			.await?;
			Ok(json!(rows.into_iter().map(decode).collect::<Result<Vec<_>>>()?))
		}
		Call::Preferences => Ok(json!(get(db, d).await?)),
		Call::Update { base, layout } if layout.valid() && (0..i64::MAX - 1).contains(&base) => {
			let mut tx = write(db).await?;
			let rev = get(&mut tx, d).await?.map_or(base, |old| base.max(old.revision));
			let row = Row {
				device: d.into(),
				issuer: h.into(),
				revision: rev.checked_add(1).ok_or("revision overflow")?,
				layout,
			};
			put(&mut tx, &row).await?;
			tx.commit().await?;
			Ok(json!(row))
		}
		_ => Err("invalid preference operation".into()),
	}
}
