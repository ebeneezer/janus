// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Local updates and replicated rows obey the same revision and issuer ordering.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	let layout = Layout {
		schema_version: 1,
		left: 300,
		mid: 420,
		theme: "dark".into(),
	};
	let update = || {
		call(
			s,
			Call::Update {
				base: 10,
				layout: layout.clone(),
			},
		)
	};
	assert_eq!(call(s, Call::Preferences).await?, Value::Null);
	let (a, b) = tokio::join!(update(), update());
	assert_ne!(a?["revision"], b?["revision"]);
	let mut row: Row = serde_json::from_value(call(s, Call::Preferences).await?)?;
	assert_eq!(row.revision, 12);
	let mut db = state(&c.database).await?;
	row.issuer.push('Z');
	row.layout.theme = "light".into();
	preferences::merge(&mut db, std::slice::from_ref(&row)).await?;
	let mut old = row.clone();
	old.issuer = s.name.clone();
	old.layout = layout;
	preferences::merge(&mut db, &[old]).await?;
	let fetch = |after: &str| call(s, Call::Replicate { after: after.into() });
	assert_eq!(fetch("").await?, json!([row]));
	assert_eq!(fetch(DEVICE).await?, json!([]));
	Ok(())
}
