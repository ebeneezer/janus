// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save},
	Result, Server, directory, receipt, trash,
};
mod storage;
use crate::janus_index::erase::Writer;
use serde_json::{Value, json};
use std::path::Path;

/// Bind destructive confirmation to this exact repository, even across name reuse.
pub(crate) fn confirmation(name: &str, id: &str) -> String {
	use aws_lc_rs::digest::{SHA256, digest};
	format!("erase:{:?}", digest(&SHA256, format!("{name}/{id}").as_bytes()))
}

pub(super) async fn run(file: &File, text: &str, name: &str, path: &Path, id: &str) -> Result<Value> {
	let c = &file.cfg;
	let next = Server::parse(text).map_err(|_| "Invalid server file.")?;
	let key = directory(&c.storage.key_exports)
		.ok_or("Missing key directory.")?
		.join(format!("{name}.key"));
	if !storage::ready(&key, path) || !receipt::matches(&key, id) {
		return Err("Check the repository key and storage permissions.");
	}
	let mut db = Writer::open(&c.database)
		.await
		.map_err(|_| "Catalog writer unavailable.")?;
	let tx = db.prepare(name, id).await.map_err(|e| {
		tracing::warn!(repo=name,reason=%e,"catalog deletion rejected");
		"Cannot clear catalog. Check the indexer and deletion setup."
	})?;
	let dest = trash::destination(c, path, id)?;
	storage::stage(path, &dest)?;
	if let Err(e) = save::install(file, text, next).await {
		storage::stage(&dest, path)?;
		return Err(e);
	}
	if tx.commit().await.is_err() {
		storage::rollback(file, text, path, &dest).await?;
		return Err("Catalog commit failed. Check the index.");
	}
	db.release();
	let pin = id.to_owned();
	tokio::task::spawn_blocking(move || storage::finish(&dest, &key, &pin))
		.await
		.map_err(|_| "Repository cleanup interrupted.")??;
	tracing::info!(repo = name, "managed repository deleted");
	Ok(json!({"removed":name}))
}
