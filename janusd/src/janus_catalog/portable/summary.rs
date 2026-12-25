// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Result, Value, archive::stamp, json};
use sqlx::Row;

/// Sum only precomputed origin roots. Empty published repositories stay visible.
pub(super) async fn read(db: &mut AnyConnection) -> Result<Value> {
	let rows = sqlx::query(
		"SELECT r.name,r.generation,
	CAST(COALESCE(SUM(n.files),0) AS SIGNED),CAST(COALESCE(SUM(n.bytes),0) AS SIGNED),MAX(n.latest_ns),
	(SELECT MAX(COALESCE(a.ended,a.started)) FROM j_gen g JOIN j_archive a USING(rid,aid)
	WHERE g.rid=r.rid AND g.generation=r.generation)
	FROM j_repo r LEFT JOIN j_origin o ON o.rid=r.rid
	LEFT JOIN j_file f ON f.oid=o.oid AND f.pid IS NULL
	LEFT JOIN j_node n ON n.fid=f.fid
	WHERE r.generation>0 GROUP BY r.rid,r.name,r.generation",
	)
	.fetch_all(db)
	.await?;
	let mut map = serde_json::Map::new();
	for row in rows {
		let name: String = row.try_get(0)?;
		let generation: i64 = row.try_get(1)?;
		let files: i64 = row.try_get(2)?;
		let bytes: i64 = row.try_get(3)?;
		let latest: Option<i64> = row.try_get(4)?;
		let written = row.try_get::<Option<i64>, _>(5)?.map(stamp).transpose()?;
		map.insert(
			name,
			json!({"generation":generation.to_string(),"files":files,"bytes":bytes.to_string(),
			"latest_ns":latest.map(|v|v.to_string()),"written":written}),
		);
	}
	Ok(Value::Object(map))
}
