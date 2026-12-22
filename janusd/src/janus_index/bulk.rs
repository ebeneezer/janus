// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Source};
use axum::body::Bytes;
use futures_util::SinkExt;
use std::path::Path;
use tokio::io::AsyncReadExt;
use tokio_postgres::Transaction;

async fn copy(tx: &Transaction<'_>, path: &Path, table: &str) -> Result<u64> {
	let mut reader = tokio::fs::File::open(path).await?;
	let sink = tx.copy_in(&format!("COPY {table} FROM STDIN BINARY")).await?;
	tokio::pin!(sink);
	let mut buf = vec![0; 262144];
	loop {
		let n = reader.read(&mut buf).await?;
		if n == 0 {
			break;
		}
		sink.as_mut().send(Bytes::copy_from_slice(&buf[..n])).await?;
	}
	Ok(sink.finish().await?)
}

pub async fn load(tx: &Transaction<'_>, src: &Source, entries: u64) -> Result<u64> {
	let mut bytes = 0;
	tx.batch_execute(
		"CREATE TEMP TABLE paths (LIKE catalog.file_path) ON COMMIT DROP;
 CREATE TEMP TABLE versions (LIKE catalog.file_version) ON COMMIT DROP;",
	)
	.await?;
	for name in [
		"archive",
		"item_block",
		"archive_block",
		"attributes",
		"xattr",
		"payload",
		"chunk",
		"extent",
		"file_path",
		"file_version",
		"member",
	] {
		let path = src.dir.path().join(format!("{name}.bin"));
		let table = match name {
			"file_path" => "pg_temp.paths".into(),
			"file_version" => "pg_temp.versions".into(),
			_ => format!("catalog.{name}"),
		};
		bytes += tokio::fs::metadata(&path).await?.len();
		if name == "member" {
			tx.batch_execute(include_str!("resolve.sql")).await?;
		}
		let n = copy(tx, &path, &table).await?;
		if matches!(name, "file_version" | "member" | "file_path") && n != entries {
			return Err("binary row mismatch".into());
		}
	}
	Ok(bytes)
}
