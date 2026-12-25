// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Restore pins and every referenced repository survive storage and pagination.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	let action = json!({"kind":"restore","target":"/srv/restore","items":[
		{"repo":"east","generation":"19","origin":1,"path":"log","file":null,"version":null,"folder":true},
		{"repo":"west","generation":"47","origin":1,"path":"raw\\377","file":5,"folder":false,
		"version":{"archive":"a".repeat(64),"started":"2026-01-01T00:00:00Z","ordinal":123}}
	]});
	let task = json!({"schema_version":1,"server":s.name,"action":action});
	let save = Call::Save {
		id: ID.into(),
		task: serde_json::from_value(task).unwrap(),
		revision: None,
		activate: false,
	};
	assert_eq!(call(s, save).await?, true);
	assert!(referenced(c, "east").await?);
	assert!(referenced(c, "west").await?);
	assert!(list(s).await?[0]["run"].is_null());
	assert_eq!(call(s, Call::Open { id: ID.into() }).await?["action"], action);
	assert_eq!(call(s, Call::Definitions { after: ID.into() }).await?, json!([]));
	assert_eq!(
		call(
			s,
			Call::Remove {
				id: ID.into(),
				revision: Some(1)
			}
		)
		.await?,
		true
	);
	Ok(())
}
