// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Repo, Result, Source, Stage, Telemetry, clock, source::Archive, writer};
mod header;
mod load;

pub(super) struct Input {
	pub archive: Archive,
	pub work: Option<tempfile::TempDir>,
	pub modern: bool,
}
impl Repo {
	pub async fn ingest(&self, db: &mut Db, src: &mut Source, aid: &str, stats: &Telemetry) -> Result<(u64, u64)> {
		let t = clock();
		let mut archive = src.header(aid).await?;
		let blocks = archive.chunks.len() as u64;
		let modern = archive.dump.is_some();
		let work = match archive.dump.take() {
			Some(dump) => dump,
			None => src.dump(&archive.name).await?,
		};
		stats.record(Stage::BorgRead, t.elapsed(), blocks, 0, false);
		let t = clock();
		let (n, bytes) = self
			.stage(
				db,
				aid,
				Input {
					archive,
					work: Some(work),
					modern,
				},
				|| src.check(),
			)
			.await?;
		stats.record(Stage::SqlImport, t.elapsed(), n, bytes, false);
		Ok((n, blocks))
	}

	pub async fn stage(
		&self,
		db: &mut Db,
		aid: &str,
		mut input: Input,
		check: impl FnOnce() -> Result<()>,
	) -> Result<(u64, u64)> {
		let mut tx = writer(db).await?;
		sqlx::query_scalar::<_, i64>(
			"SELECT rid FROM j_repo WHERE rid=? AND name=? AND borg=? AND generation=? AND coalesce(manifest,'')=?",
		)
		.bind(self.rid)
		.bind(&self.name)
		.bind(&self.borg)
		.bind(self.generation)
		.bind(&self.manifest)
		.fetch_one(&mut *tx)
		.await?;
		let oid = header::origin(&mut tx, self.rid, &input.archive.host).await?;
		let (n, bytes) = load::items(&mut tx, self.rid, oid, aid, &mut input).await?;
		header::save(&mut tx, self.rid, oid, aid, &input.archive, (&self.name, &self.borg), n).await?;
		check()?;
		tx.commit().await?;
		Ok((n, bytes))
	}
}
