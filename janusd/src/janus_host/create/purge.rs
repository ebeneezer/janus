// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	super::{disk::File, save},
	Server, directory, receipt, trash,
};
use std::fs;
pub(super) static WAKE: tokio::sync::Notify = tokio::sync::Notify::const_new();
pub(crate) async fn worker() {
	WAKE.notify_one();
	tokio::time::sleep(std::time::Duration::from_secs(2)).await;
	loop {
		tokio::select! {_=WAKE.notified()=>(),_=tokio::time::sleep(std::time::Duration::from_secs(3600))=>()}
		let activity = crate::janus_activity::begin().await;
		let guard = save::WRITER.lock().await;
		if let Ok(file) = File::load() {
			if let Err(e) = super::process().await {
				tracing::error!(%e,"trash deferred");
			}
			sweep(&file.cfg).await;
		}
		drop((guard, activity));
	}
}
async fn sweep(c: &Server) {
	let days = c.backup.purge_days;
	if days == 0 {
		return;
	}
	let Some(keys) = directory(&c.storage.key_exports) else {
		return;
	};
	let Some(root) = directory(&c.storage.repository_root) else {
		return;
	};
	let bin = root.join(".trash");
	if bin.is_symlink() {
		return;
	}
	let Ok(rows) = fs::read_dir(bin) else { return };
	let cutoff = chrono::Utc::now().timestamp() - 86400 * i64::from(days);
	for row in rows.flatten() {
		let Ok(id) = row.file_name().into_string() else {
			continue;
		};
		let path = row.path();
		if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) || trash::shared(c, &path, "", &id) {
			continue;
		}
		let marker = keys.join(format!("trash-{id}"));
		if let Err(e) = trash::purge(c, &path, &id, &marker, || receipt::expired(&marker, &id, cutoff)).await {
			tracing::error!(%e,"legacy trash deferred");
		}
	}
}
