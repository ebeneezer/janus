// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{disk::File, save, validate};
use super::{Result, Server, can_create, directory, valid};
use serde_json::{Value, json};

pub(super) async fn apply(name: String, id: String) -> Result<Value> {
	if !valid(&name) {
		return Err("Use 1–64 letters, digits, dots, underscores or hyphens. Start with a letter or digit.");
	}
	let activity = crate::janus_activity::begin().await;
	let _guard = save::WRITER
		.try_lock()
		.map_err(|_| "Server settings busy. Retry shortly.")?;
	let file = File::load()?;
	if !can_create(&file.cfg) {
		return Err("Repository creation is disabled on this server.");
	}
	validate::check(&file.cfg, &id)?;
	if file.cfg.retired.keys().any(|s| s.eq_ignore_ascii_case(&name)) {
		return Err("Name reserved for a retired repository.");
	}
	if file
		.cfg
		.repositories
		.keys()
		.chain(file.cfg.repository_ids.keys())
		.any(|s| s.eq_ignore_ascii_case(&name))
	{
		return Err("Repository name already in use.");
	}
	let mut doc = file
		.raw
		.parse::<toml_edit::DocumentMut>()
		.map_err(|_| "Invalid server file.")?;
	let path = directory(&file.cfg.storage.repository_root)
		.ok_or("Missing repository root.")?
		.join(&name);
	let key = directory(&file.cfg.storage.key_exports)
		.ok_or("Missing key directory.")?
		.join(format!("{name}.key"));
	doc["repositories"][&name] = toml_edit::value(path.to_str().ok_or("Invalid repository root.")?);
	let pin = super::stage::initialize(&path, &key, &file.cfg).await?;
	doc["repository_ids"][&name] = toml_edit::value(pin);
	let text = doc.to_string();
	let next = Server::parse(&text).map_err(|_| "Check server configuration.")?;
	save::install(&file, &text, next).await.map_err(|_| {
		tracing::error!(repo=%name,"created repository requires registration");
		"Repository created. Registration pending on the server."
	})?;
	tracing::info!(repo=%name,"added managed repository");
	drop(activity);
	Ok(json!({"name":name}))
}
