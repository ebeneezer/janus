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

fn pinned(name: &str, id: &str) -> bool {
	valid(name)
		&& id.len() == 64
		&& id.bytes().all(|x| x.is_ascii_hexdigit())
		&& std::env::var("JANUSD_PRUNE_TARGETS")
			.unwrap_or_default()
			.split(',')
			.any(|p| p == format!("{name}={id}"))
}

pub(super) async fn request(file: File, name: String, mut doc: toml_edit::DocumentMut) -> Result<Value> {
	let path = file.cfg.repositories.get(&name).ok_or("Unknown repository.")?;
	let root = std::env::var_os("JANUSD_EXISTING_ROOT").ok_or("Repository storage unavailable.")?;
	let id = std::env::var("JANUSD_PRUNE_TARGETS")
		.unwrap_or_default()
		.split(',')
		.find_map(|p| p.strip_prefix(&format!("{name}=")))
		.unwrap_or_default()
		.to_owned();
	if !pinned(&name, &id) || &std::path::PathBuf::from(root).join(&name) != path || !trash::matches(path, &id) {
		return Err("Check repository identity.");
	}
	if path.join("lock.exclusive").exists() {
		return Err("Repository busy.");
	}
	doc["retired"][&name]["id"] = toml_edit::value(id);
	doc["retired"][&name]["requested"] = toml_edit::value(chrono::Utc::now().timestamp());
	let text = doc.to_string();
	let next = Server::parse(&text).map_err(|_| "Invalid server file.")?;
	save::install(&file, &text, next).await?;
	tracing::info!(repo=%name,"repository queued for trash");
	Ok(json!({"removed":name}))
}

mod bin;
pub(crate) use bin::process;
