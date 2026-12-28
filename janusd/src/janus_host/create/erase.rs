// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save},
	Result, Server, directory,
};
mod command;
mod identity;
mod locked;
mod prompt;
mod storage;
use crate::janus_index::erase::Writer;
pub(super) use locked::Locked;
use serde_json::{Value, json};
use std::path::Path;

/// Bind destructive confirmation to this exact repository, even across name reuse.
pub(crate) fn confirmation(name: &str, id: &str) -> String {
	use aws_lc_rs::digest::{SHA256, digest};
	format!("erase:{:?}", digest(&SHA256, format!("{name}/{id}").as_bytes()))
}

pub(super) async fn run(file: &File, text: &str, name: &str, path: &Path, id: &str) -> Result<Value> {
	let c = &file.cfg;
	let two = super::borg::modern(c, crate::configuration::borg::version().as_deref())?;
	let next = Server::parse(text).map_err(|_| "Invalid server file.")?;
	let key = directory(&c.storage.key_exports)
		.ok_or("Missing key directory.")?
		.join(format!("{name}.key"));
	storage::check(path, &key, id, two)?;
	let mut db = Writer::open(&c.database)
		.await
		.map_err(|_| "Catalog writer unavailable.")?;
	let tx = db
		.prepare(name, id)
		.await
		.map_err(|_| "Cannot clear catalog. Check the indexer and deletion setup.")?;
	let op = Locked::open(c, path, id, two, false).await?;
	if let Err(e) = save::install(file, text, next.clone()).await {
		let _ = op.answer(Err(e)).await;
		return Err(e);
	}
	let result = op
		.answer(storage::validate(&next, path, id, two).and_then(|()| storage::key(&key, id)))
		.await;
	if !storage::gone(path) {
		storage::rollback(file, text, path, id, two).await?;
		return Err("Borg did not delete the repository. Settings restored.");
	}
	result?;
	tx.commit()
		.await
		.map_err(|_| "Repository deleted. Check the catalog and key export.")?;
	db.release();
	storage::key(&key, id)?;
	std::fs::remove_file(key).map_err(|_| "Repository deleted. Check the key export.")?;
	tracing::info!(repo = name, "managed repository deleted");
	Ok(json!({"removed":name}))
}
