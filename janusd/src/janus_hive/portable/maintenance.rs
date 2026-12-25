// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, Value, json, query, query_as, state, write};
mod reports;
pub(in crate::janus_hive) use reports::{read, save};

/// Advance the deadline once, retaining the most recent report.
pub(in crate::janus_hive) async fn claim(c: &Server, job: &str, days: u32, now: i64) -> Result<(i64, bool)> {
	let mut db = state(&c.database).await?;
	let mut tx = write(&mut db).await?;
	let old: Option<(i64, i64)> = query_as("SELECT span,due FROM js_maintenance WHERE server=? AND job=?")
		.bind(&c.name)
		.bind(job)
		.fetch_optional(&mut *tx)
		.await?;
	let span = i64::from(days) * 86400;
	let next = now.checked_add(span).ok_or("maintenance date overflow")?;
	let (due, claimed) = if let Some((prev, due)) = old {
		if prev == span && due > now {
			(due, false)
		} else {
			query("UPDATE js_maintenance SET span=?,due=? WHERE server=? AND job=?")
				.bind(span)
				.bind(next)
				.bind(&c.name)
				.bind(job)
				.execute(&mut *tx)
				.await?;
			(next, prev == span && span > 0)
		}
	} else {
		query("INSERT INTO js_maintenance(server,job,span,due) VALUES(?,?,?,?)")
			.bind(&c.name)
			.bind(job)
			.bind(span)
			.bind(next)
			.execute(&mut *tx)
			.await?;
		(next, false)
	};
	tx.commit().await?;
	Ok((due, claimed))
}

/// The run transition sets completed only for terminal nonrepeating tasks.
pub(in crate::janus_hive) async fn completed(c: &Server, cutoff: i64) -> Result<u64> {
	let mut db = state(&c.database).await?;
	let mut tx = write(&mut db).await?;
	let n = query("DELETE FROM js_task WHERE server=? AND running=0 AND completed BETWEEN 1 AND ?")
		.bind(&c.name)
		.bind(cutoff)
		.execute(&mut *tx)
		.await?
		.rows_affected();
	tx.commit().await?;
	Ok(n)
}
