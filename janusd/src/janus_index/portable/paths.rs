// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, QueryBuilder, Result, entry::Entry, query_scalar};
use aws_lc_rs::digest::{SHA256, digest};
use std::collections::HashMap;
mod insert;
pub(super) use insert::path;

fn parent(raw: &[u8]) -> &[u8] {
	&raw[..raw.iter().rposition(|b| *b == b'/').unwrap_or(0)]
}
fn key(raw: &[u8]) -> Vec<u8> {
	digest(&SHA256, raw).as_ref().to_vec()
}
pub(super) struct Paths {
	pub oid: i64,
	pub last: i64,
}
impl Paths {
	pub async fn new(db: &mut Db, oid: i64) -> Result<Self> {
		let last = query_scalar::<_, Option<i64>>("SELECT max(fid) FROM j_file")
			.fetch_one(db)
			.await?
			.unwrap_or_default();
		Ok(Self { oid, last })
	}
	pub async fn resolve<'a>(&mut self, db: &mut Db, items: &'a [Entry]) -> Result<HashMap<&'a [u8], i64>> {
		let mut ids: HashMap<&[u8], i64> = HashMap::from([(&[][..], 0)]);
		for e in items {
			let mut raw = e.path.as_slice();
			while ids.insert(raw, 0).is_none() {
				raw = parent(raw);
			}
		}
		let mut keys: Vec<_> = ids.keys().copied().collect();
		for batch in keys.chunks(512) {
			let mut q = QueryBuilder::new("SELECT raw,fid FROM j_file WHERE oid=");
			q.push_bind(self.oid).push(" AND path_hash IN (");
			let mut list = q.separated(",");
			for raw in batch {
				list.push_bind(key(raw));
			}
			q.push(")");
			for (raw, id) in q.build_query_as::<(Vec<u8>, i64)>().fetch_all(&mut *db).await? {
				if let Some(slot) = ids.get_mut(raw.as_slice()) {
					*slot = id;
				}
			}
		}
		keys.retain(|raw| ids[raw] == 0);
		keys.sort_unstable();
		for &raw in &keys {
			self.last = self.last.checked_add(1).ok_or("catalog overflow")?;
			ids.insert(raw, self.last);
		}
		insert::write(db, self.oid, &ids, &keys).await?;
		Ok(ids)
	}
}
