// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Db, Result, drafts, query_scalar};
use crate::janus_hive::{backend::Backend, expiry};

/// Bound memory to a list of device keys and one draft.
pub(in crate::janus_hive) async fn sweep(store: &Backend, db: &mut Db) -> Result<()> {
	let h = &store.name;
	let devices: Vec<String> = query_scalar("SELECT device FROM js_draft WHERE server=?")
		.bind(h)
		.fetch_all(&mut *db)
		.await?;
	for d in devices {
		let body = drafts::load(db, h, &d).await?;
		// Each draft can postdate the previous device's publication. Read the
		// catalog after this draft, before acquiring the state write lock.
		if body["marks"].as_array().is_some_and(|v| !v.is_empty()) && expiry::stale(&body, h, &store.versions().await?) {
			drafts::discard(db, h, &d, &body).await?;
		}
	}
	Ok(())
}
