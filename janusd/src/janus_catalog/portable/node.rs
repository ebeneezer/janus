// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AnyConnection, Query, Result, Value, archive::stamp, json};
use sqlx::{Row, any::AnyRow};

/// Shared fields for search results and directory entries.
pub(super) const SELECT: &str = "SELECT f.oid,f.path,f.label,f.fid,n.folder,n.leaf,n.versions,
 n.aid,n.ordinal,a.started,n.files,n.folders,n.bytes,n.latest_ns,o.host
 FROM j_file f JOIN j_origin o ON o.oid=f.oid JOIN j_node n ON n.fid=f.fid
 LEFT JOIN j_archive a ON a.rid=o.rid AND a.aid=n.aid ";

/// Decode a bounded page of nodes.
pub(super) async fn read(db: &mut AnyConnection, mut sql: Query) -> Result<Vec<Value>> {
	sql.build().fetch_all(db).await?.iter().map(item).collect()
}

fn item(r: &AnyRow) -> Result<Value> {
	let num = |i: usize| r.try_get::<i64, _>(i);
	let origin = num(0)?;
	let path: String = r.try_get(1)?;
	let label: String = r.try_get(if path.is_empty() { 14 } else { 2 })?;
	let folder = num(4)? != 0;
	let count = num(6)?;
	let file = if count > 0 { Some(num(3)?) } else { None };
	let latest = match r.try_get::<Option<String>, _>(7)? {
		Some(archive) => json!({"archive":archive,"ordinal":num(8)?,"started":stamp(num(9)?)?}),
		None => Value::Null,
	};
	let ns = r.try_get::<Option<i64>, _>(13)?.map(|v| v.to_string());
	Ok(
		json!({"origin":origin,"path":path,"label":label,"folder":folder,"leaf":num(5)?!=0,
		"file":file,"count":count,"files":if folder {num(10)?} else {1},
		"folders":num(11)?,"bytes":num(12)?.to_string(),"latest_ns":ns,"latest":latest}),
	)
}
