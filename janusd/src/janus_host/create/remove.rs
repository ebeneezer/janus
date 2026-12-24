// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save, validate},
	Result, erase, jobs, managed,
};
use serde_json::Value;
pub(super) async fn apply(name: String, client: String, confirm: String) -> Result<Value> {
	let _writer = save::WRITER.try_lock().map_err(|_| "Settings busy.")?;
	let file = File::load()?;
	let cfg = &file.cfg;
	validate::check(cfg, &client)?;
	let target = managed(cfg).find(|(n, _)| n == &name);
	let expected = target.as_ref().map(|(_, (_, id))| erase::confirmation(&name, id));
	if confirm != expected.as_deref().unwrap_or(&name) {
		return Err("Repository changed. Refresh before confirming deletion.");
	}
	let _jobs = jobs::LOCK.try_lock().map_err(|_| "Maintenance running.")?;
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
	if cfg.repositories.iter().any(|(n, p)| {
		n != &name && (p.starts_with(&path) || path.starts_with(p) || cfg.repository_ids.get(n) == Some(&id))
	}) {
		return Err("Repository storage is shared.");
	}
	doc["repository_ids"]
		.as_table_like_mut()
		.ok_or("Invalid registry.")?
		.remove(&name);
	erase::run(&file, &doc.to_string(), &name, &path, &id).await
}
