// SPDX-License-Identifier: GPL-3.0-or-later
//! Capture the manifest and archive headers together. Never dump the item tree as JSON.
use super::{Inventory, Result, Source, Value, command, hex, raw};
use aws_lc_rs::digest::{Context, SHA256};
use std::process::Stdio;
impl Source {
	pub(super) async fn inventory(&mut self, tx: u64) -> Result<Inventory> {
		let mut child = command::borg(self.dir.path())?
			.args([
				"list",
				"--show-version",
				"--json",
				"--format",
				"{barchive}{id}{time}{end}{hostname}{username}{bcomment}",
				"--sort-by",
				"timestamp",
				"--consider-checkpoints",
			])
			.arg(&self.repo)
			.env("TZ", "UTC")
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()?;
		let buf = command::read(&mut child, false).await?;
		let mut list: Value = serde_json::from_slice(&buf)?;
		drop(buf);
		let repo = list["repository"]["id"]
			.as_str()
			.ok_or("missing repository")?
			.to_owned();
		let mut hash = Context::new(&SHA256);
		hash.update(&tx.to_be_bytes());
		hash.update(&raw(&repo)?);
		let mut ids = Vec::new();
		for row in list["archives"].as_array_mut().ok_or("missing archives")? {
			let name = row["barchive"]
				.as_str()
				.or_else(|| row["name"].as_str())
				.ok_or("missing name")?;
			if super::checkpoint::skip(name) {
				continue;
			}
			let id = row["id"].as_str().ok_or("missing id")?.to_owned();
			if raw(&id)?.len() != 32 || self.details.insert(id.clone(), row.take()).is_some() {
				return Err("inventory mismatch".into());
			}
			hash.update(id.as_bytes());
			ids.push(id);
		}
		Ok(Inventory(repo, hex(hash.finish().as_ref()), ids))
	}
}
