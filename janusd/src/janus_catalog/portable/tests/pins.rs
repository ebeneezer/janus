// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Reader, Result, Value, json};
use crate::janus_definition::Item;
use sqlx::AnyConnection;

pub(super) async fn check(db: &Reader, conn: &mut AnyConnection, file: Value) -> Result<()> {
	let origin = &file["origin"];
	let folder = |generation: &str| {
		serde_json::from_value::<Item>(json!({
			"repo":"test","origin":origin,"path":"dir","folder":true,"generation":generation
		}))
	};
	// Server collation must never turn a space-only directory into the root.
	let mut blank = folder("1")?;
	blank.path = " ".to_string();
	assert!(db.plan(&[blank]).await.is_err());
	let old = db.plan(&[folder("1")?]).await?;
	assert_eq!((old.count, old.bytes), (1, 41));
	let now = db.plan(&[folder("2")?]).await?;
	assert_eq!((now.count, now.bytes), (2, 85));
	let pin: Item = serde_json::from_value(json!({"repo":"test","origin":origin,"path":file["path"],
		"folder":false,"generation":"1","file":file["file"],"version":{
			"archive":"11".repeat(32),"ordinal":0,"started":"2026-01-01T00:00:00Z"}}))?;
	let plan = db.plan(std::slice::from_ref(&pin)).await?;
	assert_eq!(plan.groups, old.groups);
	assert_eq!(
		plan.groups.values().next().unwrap()[0],
		(0, b"dir/file\xff".to_vec(), Some(1_000_000_000))
	);
	assert!(db.plan(&[folder("1")?, folder("2")?]).await.is_err());
	let aid = "22".repeat(32);
	sqlx::query("INSERT INTO j_gen(rid,generation,aid) SELECT rid,3,aid FROM j_gen WHERE generation=2 AND aid=?")
		.bind(aid)
		.execute(&mut *conn)
		.await?;
	sqlx::query("UPDATE j_repo SET generation=3 WHERE name='test'")
		.execute(conn)
		.await?;
	assert!(db.plan(&[folder("2")?]).await.is_err());
	assert!(db.plan(&[folder("1")?]).await.is_err());
	assert!(db.plan(&[pin]).await.is_err());
	Ok(())
}
