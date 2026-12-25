// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::janus_hive::recover;

/// Exercise the interrupted edit as persisted, without invoking the start endpoint.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	let mut db = state(&c.database).await?;
	for at in [None, Some(4_102_444_800_000u64)] {
		assert_eq!(call(s, save(s, None, false)).await?, true);
		recover(c).await?;
		let mut row = list(s).await?[0].clone();
		assert!(row["run"].is_null());
		let mut body = call(s, Call::Open { id: ID.into() }).await?;
		row["revision"] = json!(2);
		row["start_ms"] = json!(at);
		body["start_ms"] = json!(at);
		query("UPDATE js_task SET header=?,body=? WHERE id=?")
			.bind(row.to_string())
			.bind(body.to_string())
			.bind(ID)
			.execute(&mut *db)
			.await?;
		recover(c).await?;
		let waiting = list(s).await?[0]["run"].clone();
		assert_eq!(waiting["state"], "waiting");
		assert_eq!(waiting["anchor"], waiting["due"]);
		if let Some(time) = at {
			assert_eq!(waiting["due"], time)
		} else {
			assert!(waiting["due"].as_i64().unwrap() <= chrono::Utc::now().timestamp_millis())
		}
		recover(c).await?;
		assert_eq!(list(s).await?[0]["run"], waiting);
		assert_eq!(call(s, run(2, waiting, json!({"state":"stopped"}))).await?, true);
		recover(c).await?;
		assert_eq!(list(s).await?[0]["run"]["state"], "stopped");
		assert_eq!(
			call(
				s,
				Call::Remove {
					id: ID.into(),
					revision: Some(2)
				}
			)
			.await?,
			true
		);
	}
	Ok(())
}
