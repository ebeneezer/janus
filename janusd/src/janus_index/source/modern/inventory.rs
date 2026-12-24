// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Inventory, Result, Source, Value, digest, hex, raw};
use aws_lc_rs::digest::{Context, SHA256};
use std::fs;

const FIELDS: &str = "{name}{id}{time}{start}{end}{hostname}{username}{comment}{size}{nfiles}";

impl Source {
	pub(in crate::janus_index::source) async fn modern_inventory(&mut self) -> Result<Inventory> {
		let data = self
			.modern_read(self.dir.path(), &["repo-list", "--json", "--format", FIELDS])
			.await?;
		let mut list: Value = serde_json::from_slice(&data)?;
		drop(data);
		let repo = list["repository"]["id"]
			.as_str()
			.ok_or("inventory mismatch")?
			.to_owned();
		digest(&repo)?;
		for row in list["archives"].as_array_mut().ok_or("inventory mismatch")? {
			let id = row["id"].as_str().ok_or("inventory mismatch")?.to_owned();
			digest(&id)?;
			if self.details.insert(id, row.take()).is_some() {
				return Err("inventory mismatch".into());
			}
		}
		// A missing, unreadable or partial CLI listing must never imply removals.
		let mut ids = Vec::new();
		for file in fs::read_dir(self.repo.join("archives"))? {
			let file = file?;
			let id = file.file_name().into_string().map_err(|_| "inventory mismatch")?;
			if id.ends_with(".del") {
				continue;
			}
			if !file.file_type()?.is_file() || !self.details.contains_key(&id) {
				return Err("inventory mismatch".into());
			}
			ids.push(id);
		}
		if ids.len() != self.details.len() {
			return Err("inventory mismatch".into());
		}
		ids.sort_unstable();
		let mut hash = Context::new(&SHA256);
		hash.update(&raw(&repo)?);
		for id in &ids {
			hash.update(id.as_bytes())
		}
		Ok(Inventory(repo, hex(hash.finish().as_ref()), ids))
	}
}
