// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Client, Result, Source, Stage, Telemetry, Value, bulk, clock, json};
pub async fn archive(
	db: &mut Client,
	src: &mut Source,
	rid: i32,
	hash: String,
	stats: &Telemetry,
) -> Result<(u64, u64)> {
	src.send(hash).await?;
	let (host, chunks): (String, Vec<String>) = src.read().await?;
	let tx = db.transaction().await?;
	tx.batch_execute("SET LOCAL jit=off;SET LOCAL lock_timeout='3s'")
		.await?;
	let sid:i32=tx.query_one("INSERT INTO catalog.origin AS o SELECT coalesce(max(origin_id),0)+1,$1,decode($2,'hex') FROM catalog.origin ON CONFLICT(repo_id,hostname) DO UPDATE SET hostname=o.hostname RETURNING origin_id",&[&rid,&host]).await?.get(0);
	let ids: Value = tx.query_one(include_str!("base.sql"), &[&rid, &sid]).await?.get(0);
	let prior: Value = tx.query_one(include_str!("prior.sql"), &[&sid, &chunks]).await?.get(0);
	let t = clock();
	src.send(json!([ids, prior]).to_string()).await?;
	let (count, n, blocks): (u64, u64, u64) = src.read().await?;
	stats.record(Stage::BorgRead, t.elapsed(), n, 0, false);
	let t = clock();
	let bytes = bulk::load(&tx, src, n).await?;
	let aid = ids["archive"].as_i64().unwrap() as i32;
	let ok: bool = tx
		.query_one(include_str!("verify.sql"), &[&aid, &(count as i64)])
		.await?
		.get(0);
	if !ok {
		return Err("incomplete archive".into());
	}
	tx.commit().await?;
	stats.record(Stage::SqlImport, t.elapsed(), n, bytes, false);
	Ok((n, blocks))
}
