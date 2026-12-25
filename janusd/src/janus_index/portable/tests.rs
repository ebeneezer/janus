// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::janus_index::{erase::Writer, fixture};

#[tokio::test]
async fn rollback_prune_and_erase() -> Result<()> {
	for (tmp, c) in crate::janus_database::test::settings().await {
		fixture(&c).await?;
		let mut db = open(&c.database, Area::Catalog).await?;
		let id = "00".repeat(32);
		let repo = Repo::claim(&mut db, "test", &id).await?;
		let mut head = Inventory(id.clone(), "33".repeat(32), vec!["ff".repeat(32)]);
		assert!(repo.publish(&mut db, &head, || Ok(())).await.is_err());
		head.2.clear();
		let mut peer = open(&c.database, Area::Catalog).await?;
		assert_eq!(Repo::claim(&mut peer, "test", &id).await?.generation, repo.generation);
		assert!(
			repo
				.publish(&mut db, &head, || Err("repository busy".into()))
				.await
				.is_err()
		);
		assert_eq!(Repo::claim(&mut peer, "test", &id).await?.generation, repo.generation);
		drop(peer);
		let read = "SELECT versions,bytes FROM j_node JOIN j_file USING(fid) WHERE raw=?";
		let row: (i64, i64) = query_as(read)
			.bind(b"dir/file\xff".as_slice())
			.fetch_one(&mut *db)
			.await?;
		assert_eq!(row, (2, 42));
		assert_eq!(repo.publish(&mut db, &head, || Ok(())).await?, 2);
		assert!(repo.publish(&mut db, &head, || Ok(())).await.is_err());
		// Leave db idle. A new writer must acquire the lock without another query on db.
		let mut w = Writer::open(&c.database).await?;
		assert!(w.prepare("other", &id).await.is_err());
		assert!(w.prepare("test", &"11".repeat(32)).await.is_err());
		drop(w.prepare("test", &id).await?);
		let count = "SELECT count(*) FROM j_gen";
		assert_eq!(query_scalar::<_, i64>(count).fetch_one(&mut *db).await?, 3);
		w.prepare("test", &id).await?.commit().await?;
		w.release();
		assert_eq!(query_scalar::<_, i64>(count).fetch_one(&mut *db).await?, 0);
		drop((db, tmp));
	}
	crate::janus_database::test::drain().await;
	Ok(())
}
