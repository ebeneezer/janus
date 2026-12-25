// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Repo, Result, Tx, prepare, query};
pub(in crate::janus_index) async fn clear<'a>(db: &'a mut Db, name: &str, id: &str) -> Result<Tx<'a>> {
	if name.len() > 64
		|| !name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
		|| !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
		|| id.len() != 64
		|| !id.bytes().all(|b| b.is_ascii_hexdigit())
	{
		return Err("invalid repository identity".into());
	}
	let (tx, ()) = prepare(db, async |db| {
		if let Some(repo) = Repo::find(db, name, &id.to_ascii_lowercase()).await? {
			for sql in [
				"DELETE FROM j_node WHERE oid IN (SELECT oid FROM j_origin WHERE rid=?)",
				"DELETE FROM j_gen WHERE rid=?",
				"DELETE FROM j_entry WHERE rid=?",
				"DELETE FROM j_archive WHERE rid=?",
				"DELETE FROM j_file WHERE oid IN (SELECT oid FROM j_origin WHERE rid=?)",
				"DELETE FROM j_origin WHERE rid=?",
				"DELETE FROM j_repo WHERE rid=?",
			] {
				query(sql).bind(repo.rid).execute(&mut *db).await?;
			}
		}
		Ok(())
	})
	.await?;
	Ok(tx)
}
