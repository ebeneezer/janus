// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Result, query, query_as, query_scalar, write};

pub(super) struct Repo {
	pub name: String,
	pub borg: String,
	pub rid: i64,
	pub manifest: String,
	pub generation: i64,
}

impl Repo {
	pub async fn find(db: &mut Db, name: &str, borg: &str) -> Result<Option<Self>> {
		let rows: Vec<(i64, String, String, String, i64)> =
			query_as("SELECT rid,name,borg,coalesce(manifest,''),generation FROM j_repo WHERE name=? OR borg=?")
				.bind(name)
				.bind(borg)
				.fetch_all(db)
				.await?;
		match rows.as_slice() {
			[] => Ok(None),
			[(rid, n, b, manifest, generation)] if n == name && b == borg => Ok(Some(Self {
				rid: *rid,
				name: n.clone(),
				borg: b.clone(),
				manifest: manifest.clone(),
				generation: *generation,
			})),
			_ => Err("repository identity changed".into()),
		}
	}
	pub async fn claim(db: &mut Db, name: &str, borg: &str) -> Result<Self> {
		if borg.len() != 64 || !borg.bytes().all(|b| b.is_ascii_hexdigit()) {
			return Err("invalid repository identity".into());
		}
		write(db, async |db| {
			if let Some(repo) = Self::find(db, name, borg).await? {
				return Ok(repo);
			}
			let rid = query_scalar::<_, Option<i64>>("SELECT max(rid) FROM j_repo")
				.fetch_one(&mut *db)
				.await?
				.unwrap_or_default()
				.checked_add(1)
				.ok_or("catalog overflow")?;
			query("INSERT INTO j_repo(rid,name,borg,manifest,generation) VALUES (?,?,?,'',0)")
				.bind(rid)
				.bind(name)
				.bind(borg)
				.execute(&mut *db)
				.await?;
			Ok(Self {
				rid,
				name: name.into(),
				borg: borg.into(),
				manifest: String::new(),
				generation: 0,
			})
		})
		.await
	}
}
