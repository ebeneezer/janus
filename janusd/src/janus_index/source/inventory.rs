// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Inventory, Result, Source, command, hex, raw, view};
use aws_lc_rs::digest::{Context, SHA256};
use std::process::Stdio;
use tokio::io::AsyncReadExt;
#[derive(serde::Deserialize)]
struct List {
	repository: Repo,
	archives: Vec<Row>,
}
#[derive(serde::Deserialize)]
struct Repo {
	id: String,
}
#[derive(serde::Deserialize)]
struct Row {
	id: String,
	barchive: String,
}
impl Source {
	pub(super) async fn inventory(&mut self) -> Result<Inventory> {
		let work = self.dir.path();
		let root = view::location(&self.repo, work, "")?;
		let mut child = command::borg(work)?
			.args(["list", "--json", "--sort-by", "timestamp", "--consider-checkpoints"])
			.arg(root)
			.stdout(Stdio::piped())
			.spawn()?;
		let mut buf = Vec::new();
		const MAX: u64 = 128 << 20;
		child
			.stdout
			.take()
			.ok_or("Borg failed")?
			.take(MAX)
			.read_to_end(&mut buf)
			.await?;
		if buf.len() as u64 == MAX || !child.wait().await?.success() {
			self.check()?;
			return Err("Borg failed".into());
		}
		let list: List = serde_json::from_slice(&buf)?;
		let mut hash = Context::new(&SHA256);
		hash.update(&self.tx.to_be_bytes());
		let repo = list.repository.id;
		hash.update(&raw(&repo)?);
		let mut ids = Vec::new();
		for row in list.archives {
			if super::checkpoint::skip(&row.barchive) {
				continue;
			}
			if raw(&row.id)?.len() != 32 || self.names.insert(row.id.clone(), row.barchive).is_some() {
				return Err("inventory mismatch".into());
			}
			hash.update(row.id.as_bytes());
			ids.push(row.id);
		}
		Ok(Inventory(repo, hex(hash.finish().as_ref()), ids))
	}
}
