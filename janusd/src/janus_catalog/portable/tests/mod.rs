// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Area, Request, Result, Value, json, open};
use crate::janus_catalog::{database::Reader, generation, query::Catalog};
mod pagination;
mod pins;
mod search;
mod sizes;

async fn get(db: &Reader, params: Value) -> Result<Value> {
	let mut body = json!({"server":"test","repo":"test"});
	body
		.as_object_mut()
		.unwrap()
		.extend(params.as_object().unwrap().clone());
	let q: Request = serde_json::from_value(body)?;
	assert!(q.valid());
	db.page(&q).await
}

#[tokio::test]
async fn browse_and_restore() -> Result<()> {
	for (dir, c) in crate::janus_database::test::settings().await {
		crate::janus_index::fixture(&c).await?;
		sizes::check(&c).await?;
		let db = Reader::new(&c)?;
		let versions = generation::portable(&c.database).await?;
		assert_eq!(versions["test"], "2");
		let summary = get(&db, json!({"view":"repositories"})).await?;
		assert_eq!(summary["test"]["files"], 2);
		assert_eq!(summary["test"]["bytes"], "85");
		let roots = get(&db, json!({"view":"directory","generation":"2"})).await?;
		assert_eq!(roots["items"][0]["path"], "dir");
		assert_eq!(roots["items"][0]["bytes"], "85");
		assert_eq!(roots["items"][0]["folder"], true);
		assert!(get(&db, json!({"view":"archives","generation":"1"})).await.is_err());
		let archives = get(&db, json!({"view":"archives","offset":1})).await?;
		assert_eq!(archives["items"][0]["name"], "first");
		assert_eq!(archives["more"], false);
		let file = search::check(&db).await?;
		let mut conn = open(&c.database, Area::Catalog).await?;
		pins::check(&db, &mut conn, file).await?;
		pagination::check(&db, &mut conn).await?;
		drop(conn);
		drop(dir);
	}
	crate::janus_database::test::drain().await;
	Ok(())
}
