// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[async_trait::async_trait]
impl CatalogStore for Portable<'_> {
	async fn reconcile(&self, name: &str, path: &Path, stats: &Telemetry) -> Result<Value> {
		let (mut src, head) = Source::open(path).await?;
		let guard = super::super::WRITER.lock().await;
		let mut db = open(self.0, Area::Catalog).await?;
		let repo = Repo::claim(&mut db, name, &head.0).await?;
		if repo.manifest == head.1 {
			return Ok(json!({"changed":false}));
		}
		let known: HashSet<String> = query_scalar("SELECT aid FROM j_archive WHERE rid=?")
			.bind(repo.rid)
			.fetch_all(&mut *db)
			.await?
			.into_iter()
			.collect();
		let (mut entries, mut blocks, mut added) = (0, 0, 0);
		for aid in &head.2 {
			if !known.contains(aid) {
				let (n, b) = repo.ingest(&mut db, &mut src, aid, stats).await?;
				entries += n;
				blocks += b;
				added += 1;
			}
		}
		drop(src);
		let (check, current) = Source::open(path).await?;
		if current != head {
			return Ok(json!({"rescan":true}));
		}
		let start = clock();
		let removed = repo.publish(&mut db, &head, || check.check()).await?;
		let rescan = check.check().is_err();
		drop(guard);
		Ok(
			json!({"changed":true,"rescan":rescan,"added":added,"removed":removed,"decoded":entries,"chunks":blocks,"publish_ms":start.elapsed().as_millis()}),
		)
	}
}
