// SPDX-License-Identifier: GPL-3.0-or-later
use crate::janus_definition::Item;
use axum::http::StatusCode;
use std::sync::Arc;
use tokio::sync::{OwnedRwLockReadGuard, RwLockReadGuard};

/// Both the response stream and its producer must finish before a restart.
pub(in crate::janus_catalog) type Leases = (Arc<RwLockReadGuard<'static, ()>>, Vec<OwnedRwLockReadGuard<()>>);

/// Protect planning and lease repositories for the Borg producer.
pub(in crate::janus_catalog) async fn leases(
	items: &[Item],
	host: &crate::configuration::Server,
) -> Result<Leases, StatusCode> {
	let activity = crate::janus_activity::begin().await;
	let names = items.iter().map(|i| &i.repo).collect::<std::collections::BTreeSet<_>>();
	let locks = names
		.into_iter()
		.map(|name| {
			let lease = crate::janus_host::access(name)
				.try_read_owned()
				.map_err(|_| StatusCode::CONFLICT)?;
			if host.repository_ids.contains_key(name)
				&& !crate::janus_catalog::backup::pinned(host, name, &host.repositories[name])
			{
				return Err(StatusCode::CONFLICT);
			}
			Ok(lease)
		})
		.collect::<Result<_, _>>()?;
	Ok((Arc::new(activity), locks))
}
