// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Client, Result, Source, Stage, Telemetry, Value, bulk, clock, encode};
pub async fn archive(
	db: &mut Client,
	src: &mut Source,
	rid: i32,
	hash: String,
	stats: &Telemetry,
) -> Result<(u64, u64)> {
	let t = clock();
	let a = src.header(&hash).await?;
	let host = super::source::hex(&a.host);
	let tx = db.transaction().await?;
	tx.batch_execute("SET LOCAL jit=off;SET LOCAL lock_timeout='3s'")
		.await?;
	let sid:i32=tx.query_one("INSERT INTO catalog.origin AS o SELECT coalesce(max(origin_id),0)+1,$1,decode($2,'hex') FROM catalog.origin ON CONFLICT(repo_id,hostname) DO UPDATE SET hostname=o.hostname RETURNING origin_id",&[&rid,&host]).await?.get(0);
	let ids: encode::Ids = serde_json::from_value(tx.query_one(include_str!("base.sql"), &[&rid, &sid]).await?.get(0))?;
	let prior: Value = tx
		.query_one(include_str!("prior.sql"), &[&sid, &a.chunks, &a.imported])
		.await?
		.get(0);
	let aid = ids.archive;
	let (count, n, blocks) = encode::encode(src, hash, a, ids, prior).await?;
	stats.record(Stage::BorgRead, t.elapsed(), n, 0, false);
	let t = clock();
	let bytes = bulk::load(&tx, src, n).await?;
	let ok: bool = tx.query_one(include_str!("verify.sql"), &[&aid, &count]).await?.get(0);
	if !ok {
		return Err("incomplete archive".into());
	}
	src.check()?;
	tx.commit().await?;
	stats.record(Stage::SqlImport, t.elapsed(), n, bytes, false);
	Ok((n, blocks))
}
