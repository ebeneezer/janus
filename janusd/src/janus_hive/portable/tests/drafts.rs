// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Losing a draft generation must neither erase a later edit nor touch saved tasks.
pub(super) async fn check(s: &Backend, c: &Server) -> Result<()> {
	let draft = |generation: &str| {
		json!({"schema_version":1,"server":s.name,"forms":[],
		"marks":[[json!([s.name,"home",generation,1,""]).to_string(),{}]]})
	};
	let store = |body| call(s, Call::StoreDraft { body });
	let mut catalog = open(&c.database, Area::Catalog).await?;
	query("INSERT INTO j_repo(rid,name,borg,manifest,generation) VALUES(1,'home',?,'',1)")
		.bind("a".repeat(64))
		.execute(&mut *catalog)
		.await?;
	call(s, save(s, None, false)).await?;
	store(draft("1")).await?;
	assert_eq!(call(s, Call::Draft).await?, draft("1"));
	query("UPDATE j_repo SET generation=2 WHERE rid=1")
		.execute(&mut *catalog)
		.await?;
	assert!(call(s, Call::Draft).await?.is_null());
	store(draft("2")).await?;
	store(draft("1")).await?;
	s.open().await?.discard(&s.name, DEVICE, &draft("1")).await?;
	assert_eq!(call(s, Call::Draft).await?, draft("2"));
	query("UPDATE j_repo SET generation=3 WHERE rid=1")
		.execute(&mut *catalog)
		.await?;
	let mut db = state(&c.database).await?;
	super::super::sweep::sweep(s, &mut db).await?;
	assert!(super::super::drafts::load(&mut db, &s.name, DEVICE).await?.is_null());
	assert_eq!(list(s).await?[0]["revision"], 1);
	store(draft("3")).await?;
	store(Value::Null).await?;
	assert!(call(s, Call::Draft).await?.is_null());
	Ok(())
}
