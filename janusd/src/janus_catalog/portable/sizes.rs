// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Area, Connection, Database, Query, Result, open};
use aws_lc_rs::digest::{SHA256, digest};
use std::collections::BTreeMap;

/// One indexed lookup per path. Check the original bytes as well as the path hash.
pub(in crate::janus_catalog) async fn sizes(
	d: &Database,
	repo: &str,
	host: &str,
	paths: &[String],
) -> Result<BTreeMap<String, u64>> {
	let mut db = open(d, Area::Catalog).await?;
	let mut tx = db.begin().await?;
	let mut sizes = BTreeMap::new();
	for batch in paths.chunks(512) {
		let mut q = Query::new(
			"SELECT f.raw,n.bytes FROM j_repo r JOIN j_origin o ON o.rid=r.rid
 JOIN j_file f ON f.oid=o.oid JOIN j_node n ON n.fid=f.fid WHERE r.generation>0 AND r.name=",
		);
		q.push_bind(repo)
			.push(" AND o.host=")
			.push_bind(host)
			.push(" AND f.path_hash IN (");
		let mut list = q.separated(",");
		for p in batch {
			list.push_bind(digest(&SHA256, p.as_bytes()).as_ref().to_vec());
		}
		q.push(")");
		for (raw, n) in q.build_query_as::<(Vec<u8>, i64)>().fetch_all(&mut *tx).await? {
			let path = String::from_utf8(raw)?;
			if batch.contains(&path) {
				sizes.insert(path, n.try_into()?);
			}
		}
	}
	tx.commit().await?;
	Ok(sizes)
}
