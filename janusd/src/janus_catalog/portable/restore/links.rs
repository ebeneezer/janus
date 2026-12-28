// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg 1 records the name of the original instead of the hard link's size.
use super::{Occurrence, Plan, Result};
use aws_lc_rs::digest::{SHA256, digest};
use sqlx::{AnyConnection, QueryBuilder};
use std::collections::HashSet;

pub(super) type Row = (String, i64, Vec<u8>, i64, Option<i64>, Option<Vec<u8>>, i64, i64);

pub(super) struct Link {
	pub row: Occurrence,
	pub path: Vec<u8>,
	pub rid: i64,
	pub ordinal: i64,
}

pub(super) fn original(mut raw: &[u8]) -> Result<Vec<u8>> {
	let item = rmpv::decode::read_value(&mut raw)?;
	let name = item
		.as_map()
		.and_then(|m| m.iter().find(|(k, _)| k.as_slice() == Some(b"source"))?.1.as_slice())
		.ok_or("missing original")?;
	Ok(name.to_vec())
}

pub(super) async fn resolve(
	links: &mut [Link],
	db: &mut AnyConnection,
	i: &super::Item,
	plan: &mut Plan,
	paths: &mut HashSet<Vec<u8>>,
) -> Result<()> {
	for batch in links.chunks_mut(128) {
		let mut q = QueryBuilder::new("");
		for (index, link) in batch.iter().enumerate() {
			if index > 0 {
				q.push(" UNION ALL ");
			}
			q.push("SELECT MAX(e.bytes) FROM j_file f JOIN j_entry e ON e.fid=f.fid WHERE f.oid=")
				.push_bind(i64::from(i.origin))
				.push(" AND f.path_hash=")
				.push_bind(digest(&SHA256, &link.path).as_ref().to_vec())
				.push(" AND f.raw=")
				.push_bind(&link.path)
				.push(" AND e.rid=")
				.push_bind(link.rid)
				.push(" AND e.aid=")
				.push_bind(&link.row.0)
				.push(" AND e.ordinal<")
				.push_bind(link.ordinal)
				.push(" AND (e.mode>>12)=8 HAVING count(*)=1");
		}
		let sizes = q.build_query_scalar::<i64>().fetch_all(&mut *db).await?;
		if sizes.len() != batch.len() {
			return Err("ambiguous hard link".into());
		}
		for (link, n) in batch.iter_mut().zip(sizes) {
			let mut row = std::mem::take(&mut link.row);
			row.3 = n;
			plan.push(paths, &i.repo, row)?;
		}
	}
	Ok(())
}
