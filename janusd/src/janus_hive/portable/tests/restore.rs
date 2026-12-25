// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Restore pins and every referenced repository survive storage and pagination.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	let action = json!({"kind":"restore","target":"/srv/restore","items":[
		{"repo":"east","generation":"19","origin":1,"path":"log","file":null,"version":null,"folder":true},
		{"repo":"west","generation":"47","origin":1,"path":"raw\\377","file":5,"folder":false,
		"version":{"archive":"a".repeat(64),"started":"2026-01-01T00:00:00Z","ordinal":123}}
	]});
	let restore = |revision, activate, start_ms: Option<u64>| Call::Save {
		id: ID.into(),
		task: serde_json::from_value(json!({"schema_version":1,"server":s.name,"action":action,
		"interval_minutes":60,"start_ms":start_ms}))
		.unwrap(),
		revision,
		activate,
	};
	assert!(call(s, restore(None, true, None)).await.is_err());
	assert_eq!(call(s, restore(None, false, None)).await?, true);
	assert!(referenced(c, "east").await?);
	assert!(referenced(c, "west").await?);
	assert!(list(s).await?[0]["run"].is_null());
	assert!(call(s, restore(Some(1), false, None)).await.is_err());
	assert_eq!(call(s, save(s, Some(1), true)).await?, false);
	let at = 4_102_444_800_000;
	assert_eq!(call(s, restore(Some(1), true, Some(at))).await?, true);
	let row = &list(s).await?[0];
	assert_eq!(row["run"], json!({"state":"waiting","due":at,"anchor":at}));
	assert_eq!(row["interval_minutes"], 60);
	assert_eq!(call(s, restore(Some(2), true, None)).await?, true);
	let now = &list(s).await?[0]["run"];
	assert_eq!(now["state"], "waiting");
	assert!(now["due"].as_u64().unwrap() < at);
	assert_eq!(call(s, Call::Open { id: ID.into() }).await?["action"], action);
	assert_eq!(call(s, Call::Definitions { after: ID.into() }).await?, json!([]));
	assert_eq!(
		call(
			s,
			Call::Remove {
				id: ID.into(),
				revision: Some(3)
			}
		)
		.await?,
		true
	);
	Ok(())
}
