// SPDX-License-Identifier: GPL-3.0-or-later
//! Existing repositories have dedicated bind mounts. Queue the move after configuration reload.
use super::{
	super::{disk::File, save},
	Result, Server, directory, trash, valid,
};
use serde_json::{Value, json};

#[derive(Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Retired {
	pub id: String,
	pub requested: i64,
}

fn pinned(c: &Server, name: &str, id: &str) -> bool {
	valid(name)
		&& id.len() == 64
		&& id.bytes().all(|x| x.is_ascii_hexdigit())
		&& c.repository_ids.get(name).is_some_and(|p| p == id)
}

pub(super) async fn request(file: File, name: String, mut doc: toml_edit::DocumentMut) -> Result<Value> {
	let path = file.cfg.repositories.get(&name).ok_or("Unknown repository.")?;
	let root = directory(&file.cfg.storage.existing_root).ok_or("Repository storage unavailable.")?;
	let id = file
		.cfg
		.repository_ids
		.get(&name)
		.ok_or("Unknown repository identity.")?;
	if !pinned(&file.cfg, &name, id) || &root.join(&name) != path || !trash::matches(path, id) {
		return Err("Check repository identity.");
	}
	if path.join("lock.exclusive").exists() {
		return Err("Repository busy.");
	}
	doc["retired"][&name]["id"] = toml_edit::value(id.as_str());
	doc["retired"][&name]["requested"] = toml_edit::value(chrono::Utc::now().timestamp());
	let text = doc.to_string();
	let next = Server::parse(&text).map_err(|_| "Invalid server file.")?;
	save::install(&file, &text, next).await?;
	super::purge::WAKE.notify_one();
	tracing::info!(repo=%name,"repository queued for trash");
	Ok(json!({"removed":name}))
}

mod bin;
pub(crate) use bin::process;
