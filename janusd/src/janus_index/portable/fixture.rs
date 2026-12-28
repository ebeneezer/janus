// SPDX-License-Identifier: GPL-3.0-or-later
//! Database fixtures use only binary metadata. No Borg calls.
use super::{Area, Inventory, Repo, Result, archive::Input, json, open, source::Archive};
use rmpv::Value as V;
pub(super) fn item(path: &[u8], n: i64) -> Result<Vec<u8>> {
	let mut out = vec![];
	let v = V::Map(vec![
		("path".into(), V::Binary(path.to_vec())),
		("size".into(), (40 + n).into()),
		("mtime".into(), (n * 1_000_000_000).into()),
		("mode".into(), 0o100644.into()),
	]);
	rmpv::encode::write_value(&mut out, &v)?;
	Ok(out)
}
pub(super) fn input(n: i64, raw: &[u8]) -> Result<Input> {
	let work = tempfile::tempdir()?;
	let mut chunks = vec![];
	for (i, piece) in raw.chunks(23).enumerate() {
		let hash = format!("{i:064x}");
		std::fs::write(work.path().join(format!("{i:06}_{hash}.items")), piece)?;
		chunks.push(hash);
	}
	let archive = Archive {
		host: b"sample".to_vec(),
		meta: json!({"time":format!("2026-01-0{n}T00:00:00")}),
		name: if n == 1 { "first" } else { "second" }.into(),
		chunks,
		imported: false,
		modern: false,
		dump: None,
	};
	Ok(Input {
		archive,
		work: Some(work),
		modern: false,
	})
}
/// Publish two successive generations for reader and writer tests.
pub(crate) async fn fixture(c: &crate::configuration::Server) -> Result<()> {
	let mut db = open(&c.database, Area::Catalog).await?;
	let mut head = Inventory("00".repeat(32), String::new(), vec![]);
	for n in 1..=2 {
		let r = Repo::claim(&mut db, "test", &head.0).await?;
		let mut raw = item(b"dir/file\xff", n)?;
		if n == 2 {
			raw.extend(item(b"dir/extra", 3)?);
		}
		let id = n.to_string().repeat(64);
		r.stage(&mut db, &id, input(n, &raw)?, || Ok(())).await?;
		head.1 = format!("{n:064x}");
		head.2.push(id);
		r.publish(&mut db, &head, || Ok(())).await?;
	}
	Ok(())
}
