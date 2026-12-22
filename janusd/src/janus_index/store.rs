// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CatalogStore, Client, Path, Postgres, Result, Source, Telemetry, Value, ingest, json, publish};
use std::collections::HashSet;
use tokio_postgres::NoTls;
async fn connect() -> Result<Client> {
	let file = crate::janus_catalog::credential("indexer")?;
	let mut cfg: tokio_postgres::Config = std::fs::read_to_string(file)?.trim().parse()?;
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
impl CatalogStore for Postgres {
	async fn reconcile(&self, name: &str, path: &Path, stats: &Telemetry) -> Result<Value> {
		let (mut src, head) = Source::open(path).await?;
		let mut db = connect().await?;
		let (rid, old) = publish::lock(&db, name, &head.0).await?;
		if old == head.1 {
			src.finish().await?;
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
		src.finish().await?;
		let (check, current) = Source::open(path).await?;
		check.finish().await?;
		if current != head {
			return Ok(json!({"rescan":true}));
		}
		let start = super::clock();
		let removed = publish::apply(&mut db, rid, &old, &head).await?;
		Ok(
			json!({"changed":true,"added":added,"removed":removed,"decoded":entries,"chunks":blocks,"publish_ms":start.elapsed().as_millis()}),
		)
	}
}
