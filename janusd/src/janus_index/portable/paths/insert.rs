// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::display;
use super::{Db, HashMap, QueryBuilder, Result, key, parent};

pub(in crate::janus_index::portable) fn path(raw: &[u8]) -> String {
	raw.split(|b| *b == b'/').map(display).collect::<Vec<_>>().join("/")
}

pub(super) async fn write(db: &mut Db, oid: i64, ids: &HashMap<&[u8], i64>, mut keys: &[&[u8]]) -> Result<()> {
	const SQL: &str = "INSERT INTO j_file(fid,oid,pid,raw,path_hash,path,parent,label,folded_path,folded_label) ";
	while !keys.is_empty() {
		let mut n = 0;
		let mut bytes = 0;
		while n < keys.len() && n < 256 && bytes < 65536 {
			bytes += keys[n].len();
			n += 1;
		}
		let mut q = QueryBuilder::new(SQL);
		q.push_values(&keys[..n], |mut row, &raw| {
			let p = parent(raw);
			let pid = (!raw.is_empty()).then(|| ids[p]);
			let path = path(raw);
			let (parent, label) = path.rsplit_once('/').unwrap_or(("", &path));
			row.push_bind(ids[raw])
				.push_bind(oid)
				.push_bind(pid)
				.push_bind(raw)
				.push_bind(key(raw))
				.push_bind(&path)
				.push_bind(parent)
				.push_bind(label)
				.push_bind(path.to_lowercase())
				.push_bind(label.to_lowercase());
		});
		q.build().execute(&mut *db).await?;
		keys = &keys[n..];
	}
	Ok(())
}
