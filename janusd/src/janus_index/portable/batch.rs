// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, QueryBuilder, Result, entry::Entry, paths::Paths};
pub(super) struct Batch {
	pub items: Vec<Entry>,
	pub bytes: usize,
}
impl Batch {
	pub fn new() -> Self {
		Self {
			items: vec![],
			bytes: 0,
		}
	}
	pub async fn write(self, db: &mut Db, paths: &mut Paths, rid: i64, aid: &str) -> Result<()> {
		let ids = paths.resolve(db, &self.items).await?;
		let mut query =
			QueryBuilder::new("INSERT INTO j_entry(rid,aid,ordinal,fid,mode,bytes,mtime,uid,gid,uname,gname,doc,meta) ");
		query.push_values(&self.items, |mut row, e| {
			row.push_bind(rid)
				.push_bind(aid)
				.push_bind(e.ordinal)
				.push_bind(ids[e.path.as_slice()])
				.push_bind(e.mode)
				.push_bind(e.bytes)
				.push_bind(e.mtime)
				.push_bind(e.uid)
				.push_bind(e.gid)
				.push_bind(e.user.as_deref())
				.push_bind(e.group.as_deref())
				.push_bind(&e.doc)
				.push_bind(&e.meta);
		});
		if query.build().execute(db).await?.rows_affected() != self.items.len() as u64 {
			return Err("binary row mismatch".into());
		}
		Ok(())
	}
}
