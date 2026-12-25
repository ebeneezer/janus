// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{display, encode::stamp, query, query_scalar, source::bytes};
use super::{Archive, Db, Result};

pub(super) async fn origin(db: &mut Db, rid: i64, raw: &[u8]) -> Result<i64> {
	let host = display(raw);
	if let Some(oid) = query_scalar("SELECT oid FROM j_origin WHERE rid=? AND host=?")
		.bind(rid)
		.bind(&host)
		.fetch_optional(&mut *db)
		.await?
	{
		return Ok(oid);
	}
	let oid = query_scalar::<_, Option<i64>>("SELECT max(oid) FROM j_origin")
		.fetch_one(&mut *db)
		.await?
		.unwrap_or_default()
		.checked_add(1)
		.ok_or("catalog overflow")?;
	query("INSERT INTO j_origin(oid,rid,host) VALUES (?,?,?)")
		.bind(oid)
		.bind(rid)
		.bind(host)
		.execute(db)
		.await?;
	Ok(oid)
}
pub(super) async fn save(
	db: &mut Db,
	rid: i64,
	oid: i64,
	aid: &str,
	a: &Archive,
	repo: (&str, &str),
	n: u64,
) -> Result<()> {
	let m = &a.meta;
	let start = m["time"].as_str().ok_or("missing archive timestamp")?;
	let end = m["time_end"].as_str().unwrap_or(start);
	let title = display(a.name.as_bytes());
	let mut doc = vec![
		repo.0.into(),
		repo.1.into(),
		display(&a.host),
		title.clone(),
		aid.into(),
		start.replace('T', " "),
		end.replace('T', " "),
		n.to_string(),
		"false".into(),
	];
	for key in ["username", "comment"] {
		if !m[key].is_null() {
			doc.push(display(&bytes(&m[key])?));
		}
	}
	for key in ["nfiles", "size", "csize"] {
		if let Some(v) = m[key].as_i64() {
			doc.push(v.to_string());
		}
	}
	query("INSERT INTO j_archive(rid,aid,oid,title,started,ended,meta,doc) VALUES (?,?,?,?,?,?,?,?)")
		.bind(rid)
		.bind(aid)
		.bind(oid)
		.bind(title)
		.bind(stamp(start)?)
		.bind(stamp(end)?)
		.bind(serde_json::to_vec(&(m, &a.chunks))?)
		.bind(doc.join("\n").to_lowercase())
		.execute(db)
		.await?;
	Ok(())
}
