// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A duplicate activation or competing claim must never start a second run.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	assert!(portable_idle(c).await?);
	assert_eq!(call(s, save(s, None, true)).await?, true);
	assert_eq!(call(s, save(s, None, true)).await?, false);
	let h = &list(s).await?[0];
	assert_eq!(h["name"], "O'Brien — Köln");
	assert_eq!(h["run"]["state"], "waiting");
	assert!(referenced(c, "home").await?);
	assert!(!referenced(c, "Home").await?);
	let edit = || call(s, save(s, Some(1), true));
	let (a, b) = tokio::join!(edit(), edit());
	assert_ne!(a?, b?);
	let claim = |r, row: &Value| run(r, row["run"].clone(), json!({"state":"running"}));
	assert_eq!(call(s, claim(1, h)).await?, false);
	let current = &list(s).await?[0];
	assert_eq!(current["run"]["state"], "waiting");
	let start = || call(s, claim(2, current));
	let (a, b) = tokio::join!(start(), start());
	assert_ne!(a?, b?);
	assert!(!portable_idle(c).await?);
	assert_eq!(call(s, save(s, Some(2), false)).await?, false);
	assert_eq!(call(s, save(s, Some(2), true)).await?, false);
	assert_eq!(
		call(
			s,
			Call::Remove {
				id: ID.into(),
				revision: Some(2)
			}
		)
		.await?,
		false
	);
	let finish = || run(2, json!({"state":"running"}), json!({"state":"complete"}));
	assert_eq!(call(s, finish()).await?, true);
	assert_eq!(call(s, finish()).await?, false);
	assert!(portable_idle(c).await?);
	let stamp = list(s).await?[0]["completed_ms"].as_i64().unwrap();
	assert_eq!(maintenance::completed(c, stamp, stamp - 1).await?, 0);
	assert_eq!(maintenance::completed(c, stamp + 1, stamp).await?, 1);
	assert!(list(s).await?.as_array().unwrap().is_empty());
	assert!(!referenced(c, "home").await?);
	Ok(())
}
