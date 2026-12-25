// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Area, Repo, Result, fixture, open, query_as, query_scalar};

#[tokio::test]
async fn retry_incomplete_batch_and_preserve_duplicates() -> Result<()> {
	for (tmp, c) in crate::janus_database::test::settings().await {
		let mut db = open(&c.database, Area::Catalog).await?;
		let r = Repo::claim(&mut db, "one", &"ff".repeat(32)).await?;
		let id = "ee".repeat(32);
		let data = fixture::item(b"x/\\\xff", 1)?;
		let bytes = data.repeat(257);
		let bad = fixture::input(1, &bytes[..bytes.len() - 1])?;
		assert!(r.stage(&mut db, &id, bad, || Ok(())).await.is_err());
		let n: i64 = query_scalar("SELECT count(*) FROM j_entry").fetch_one(&mut *db).await?;
		assert_eq!(n, 0);
		let ok = fixture::input(1, &bytes)?;
		assert_eq!(r.stage(&mut db, &id, ok, || Ok(())).await?.0, 257);
		let row: (i64, i64, i64) = query_as("SELECT count(*),count(DISTINCT fid),max(ordinal) FROM j_entry")
			.fetch_one(&mut *db)
			.await?;
		assert_eq!(row, (257, 1, 256));
		let record: Vec<u8> = query_scalar("SELECT meta FROM j_entry WHERE ordinal=256")
			.fetch_one(&mut *db)
			.await?;
		assert_eq!(record, data);
		drop((db, tmp));
	}
	crate::janus_database::test::drain().await;
	Ok(())
}
