// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Preserve revision checks and repeating tasks.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	assert_eq!(call(s, save(s, Some(1), false)).await?, false);
	assert_eq!(call(s, save(s, Some(1), true)).await?, false);
	assert_eq!(call(s, save(s, None, false)).await?, true);
	assert!(list(s).await?[0]["run"].is_null());
	let mut disabled = save(s, Some(1), true);
	if let Call::Save { task, .. } = &mut disabled {
		task.disabled = true;
	}
	assert!(call(s, disabled).await.is_err());
	let toggle = |revision, disabled| Call::Toggle {
		id: ID.into(),
		revision,
		disabled,
	};
	assert_eq!(call(s, toggle(1, true)).await?, true);
	assert_eq!(call(s, toggle(1, false)).await?, false);
	assert_eq!(call(s, Call::Open { id: ID.into() }).await?["disabled"], true);
	let claim = |r| run(r, Value::Null, json!({"state":"complete"}));
	assert_eq!(call(s, claim(2)).await?, false);
	assert_eq!(call(s, save(s, Some(2), true)).await?, false);
	assert_eq!(call(s, toggle(2, false)).await?, true);
	crate::janus_hive::recover(c).await?;
	assert!(list(s).await?[0]["run"].is_null());
	let mut change = save(s, Some(3), false);
	if let Call::Save { task, .. } = &mut change {
		task.interval_minutes = Some(60);
	}
	assert_eq!(call(s, change).await?, true);
	let waiting = &list(s).await?[0]["run"];
	assert_eq!(waiting["state"], "waiting");
	assert_eq!(
		call(s, run(4, waiting.clone(), json!({"state":"complete"}))).await?,
		true
	);
	assert_eq!(maintenance::completed(c, i64::MAX, i64::MAX).await?, 0);
	assert_eq!(list(s).await?[0]["revision"], 4);
	let other = "b".repeat(64);
	assert!(
		s.open()
			.await?
			.handle(s, &other, Call::Open { id: ID.into() })
			.await?
			.is_null()
	);
	let remove = |r| Call::Remove {
		id: ID.into(),
		revision: Some(r),
	};
	assert_eq!(call(s, remove(2)).await?, false);
	assert_eq!(call(s, remove(4)).await?, true);
	Ok(())
}
