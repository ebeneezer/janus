// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	portable::{Area, open},
	*,
};
use sqlx::query;
#[tokio::test]
async fn bootstrap_contract() -> Result<()> {
	for (temp, c) in test::settings().await {
		let d = &c.database;
		setup(d).await?;
		assert!(idle(&c).await?);
		let mut db = open(d, Area::Catalog).await?;
		// Recover a bootstrap interrupted between index creation and schema publication.
		query("UPDATE j_meta SET rev=0 WHERE id=1").execute(&mut *db).await?;
		if d.backend == Some(Backend::Mysql) {
			query("DROP INDEX children ON j_file").execute(&mut *db).await?;
		}
		setup(d).await?;
		if d.backend == Some(Backend::Mysql) {
			query("SELECT fid FROM j_file FORCE INDEX (children) LIMIT 1")
				.fetch_optional(&mut *db)
				.await?;
		}
		query("CREATE TABLE foreign_data (id BIGINT)").execute(&mut *db).await?;
		assert!(setup(d).await.is_err());
		query("DROP TABLE foreign_data").execute(&mut *db).await?;
		setup(d).await?;
		query("DROP TABLE j_file").execute(&mut *db).await?;
		assert!(setup(d).await.is_err());
		if d.sqlite() {
			assert_eq!(std::fs::read_dir(temp.path())?.count(), 1);
			let alias = temp.path().join("other.sqlite3");
			std::os::unix::fs::symlink(&d.catalog, &alias)?;
			let mut other = d.clone();
			other.catalog = alias.to_str().unwrap().into();
			assert!(!d.accepts(&other));
			assert!(setup(&other).await.is_err());
		}
	}
	crate::janus_database::test::drain().await;
	Ok(())
}
#[test]
fn address_and_identifiers() {
	let mut d = Database {
		backend: Some(Backend::Mariadb),
		host: "host".into(),
		user: "login".into(),
		catalog: "index1".into(),
		state: "state1".into(),
		..Default::default()
	};
	assert!(d.validate().is_ok());
	for invalid in ["mysql", "state1", "name'", "name x", "host.net", "a%"] {
		d.catalog = invalid.into();
		assert!(d.validate().is_err());
	}
}
