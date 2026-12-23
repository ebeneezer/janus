// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save, validate},
	Result, managed, trash,
};
use serde_json::{Value, json};
pub(super) async fn apply(name: String, client: String) -> Result<Value> {
	let _writer = save::WRITER.try_lock().map_err(|_| "Settings busy.")?;
	let file = File::load()?;
	let cfg = &file.cfg;
	let target = managed(cfg).find(|(n, _)| n == &name);
	validate::check(cfg, &client)?;
	let _lease = crate::janus_host::access(&name)
		.try_write_owned()
		.map_err(|_| "Repository busy.")?;
	if crate::janus_hive::referenced(cfg, &name)
		.await
		.map_err(|_| "Cannot verify task list.")?
	{
		return Err("Remove or edit tasks using this repository first.");
	}
	let mut doc = file
		.raw
		.parse::<toml_edit::DocumentMut>()
		.map_err(|_| "Invalid server file.")?;
	doc["repositories"]
		.as_table_like_mut()
		.ok_or("Invalid repositories.")?
		.remove(&name);
	let Some((_, (path, id))) = target else {
		return super::retired::request(file, name, doc).await;
	};
	doc["repository_ids"]
		.as_table_like_mut()
		.ok_or("Invalid registry.")?
		.remove(&name);
	let text = doc.to_string();
	let next = crate::configuration::Server::parse(&text).map_err(|_| "Invalid server file.")?;
	let dest = trash::destination(cfg, &path, &id)?;
	std::fs::rename(&path, &dest).map_err(|_| "Cannot move repository.")?;
	if let Err(e) = save::install(&file, &text, next).await {
		if !path.exists() {
			let _ = std::fs::rename(&dest, &path);
		}
		return Err(e);
	}
	tracing::info!(repo=%name,"repository moved to trash");
	trash::record(cfg, &name, &id)?;
	Ok(json!({"removed":name}))
}
