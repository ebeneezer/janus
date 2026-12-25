// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CatalogStore, Client, Path, Postgres, Result, Source, Telemetry, Value, ingest, json, publish};
use std::collections::HashSet;
use tokio_postgres::NoTls;
pub(super) async fn connect(d: &crate::configuration::Database) -> Result<Client> {
	let mut cfg = d.connection(&d.catalog)?;
	let (db, conn) = cfg
		.application_name("janusd-indexer")
		.connect_timeout(std::time::Duration::from_secs(5))
		.connect(NoTls)
		.await?;
	tokio::spawn(async move {
		let _ = conn.await;
	});
	Ok(db)
}
#[async_trait::async_trait]
impl CatalogStore for Postgres<'_> {
	async fn reconcile(&self, name: &str, path: &Path, stats: &Telemetry) -> Result<Value> {
		let (mut src, head) = Source::open(path).await?;
		let _writer = super::WRITER.lock().await;
		let mut db = connect(self.0).await?;
		let (rid, old) = publish::lock(&db, name, &head.0).await?;
		if old == head.1 {
			drop(src);
			return Ok(json!({"changed":false}));
		}
		let rows=db.query("SELECT encode(a.borg_id,'hex') FROM catalog.archive a JOIN catalog.origin USING(origin_id) WHERE repo_id=$1 AND NOT checkpoint",&[&rid]).await?;
		let known: HashSet<String> = rows.iter().map(|r| r.get(0)).collect();
		let (mut entries, mut blocks, mut added) = (0, 0, 0);
		for hash in &head.2 {
			if !known.contains(hash) {
				let (n, b) = ingest::archive(&mut db, &mut src, rid, hash.clone(), stats).await?;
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
		let start = super::clock();
		let removed = publish::apply(&mut db, rid, &old, &head, &check).await?;
		let rescan = check.check().is_err();
		Ok(
			json!({"changed":true,"rescan":rescan,"added":added,"removed":removed,"decoded":entries,"chunks":blocks,"publish_ms":start.elapsed().as_millis()}),
		)
	}
}
