// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save},
	directory, trash,
};
use std::{fs, path::Path};
pub(super) static WAKE: tokio::sync::Notify = tokio::sync::Notify::const_new();
pub(crate) async fn worker() {
	WAKE.notify_one();
	tokio::time::sleep(std::time::Duration::from_secs(2)).await;
	loop {
		tokio::select! { _=WAKE.notified()=>(),_=tokio::time::sleep(std::time::Duration::from_secs(3600))=>() }
		let _guard = save::WRITER.lock().await;
		if let Err(e) = tokio::task::spawn_blocking(sweep).await {
			tracing::warn!(%e,"trash worker failed");
		}
	}
}
fn sweep() {
	let Ok(file) = File::load() else { return };
	if let Err(e) = super::process() {
		tracing::error!(%e,"trash deferred")
	}
	let days = file.cfg.backup.purge_days;
	if days == 0 {
		return;
	}
	let Some(keys) = directory(&file.cfg.storage.key_exports) else {
		return;
	};
	let Ok(bin) = trash::bin(&file.cfg) else { return };
	let Ok(rows) = fs::read_dir(bin) else { return };
	let cutoff = chrono::Utc::now().timestamp() - 86400 * i64::from(days);
	for row in rows.flatten() {
		let Some(id) = row.file_name().to_str().map(String::from) else {
			continue;
		};
		if id.len() != 64
			|| !id.bytes().all(|b| b.is_ascii_hexdigit())
			|| file.cfg.repository_ids.values().any(|i| i == &id)
		{
			continue;
		}
		let path = row.path();
		if file.cfg.repositories.values().any(|p| p.starts_with(&path)) {
			continue;
		}
		let marker = keys.join(format!("trash-{id}"));
		if super::receipt::expired(&marker, &id, cutoff) && trash::matches(&path, &id) {
			purge(&path, &marker)
		}
	}
}

fn purge(path: &Path, marker: &Path) {
	if fs::remove_dir_all(path).is_ok() {
		let _ = fs::remove_file(marker);
		tracing::info!("expired repository purged");
	} else {
		tracing::error!("could not purge expired repository")
	}
}
