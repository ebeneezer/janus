// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{batch::Batch, decode::Decoder, paths::Paths};
use super::{Db, Input, Result};

pub(super) async fn items(db: &mut Db, rid: i64, oid: i64, aid: &str, input: &mut Input) -> Result<(u64, u64)> {
	let mut paths = Paths::new(db, oid).await?;
	let (out, mut stream) = tokio::sync::mpsc::channel(2);
	let decoder = Decoder {
		out,
		modern: input.modern,
		imported: input.archive.imported,
		batch: Batch::new(),
		count: 0,
	};
	let work = input.work.take().ok_or("missing item stream")?;
	let chunks = std::mem::take(&mut input.archive.chunks);
	let reader = tokio::task::spawn_blocking(move || decoder.read(work, chunks));
	let (mut n, mut bytes) = (0i64, 0u64);
	while let Some(batch) = stream.recv().await {
		n += batch.items.len() as i64;
		bytes += batch.bytes as u64;
		batch.write(db, &mut paths, rid, aid).await?;
	}
	let (count, chunks) = reader.await??;
	input.archive.chunks = chunks;
	if count != n {
		return Err("incomplete archive".into());
	}
	if n == 0 {
		paths.resolve(db, &[]).await?;
	}
	Ok((n as u64, bytes))
}
