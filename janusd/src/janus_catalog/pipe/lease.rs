// SPDX-License-Identifier: GPL-3.0-or-later
use crate::janus_definition::Item;
use axum::http::StatusCode;
pub(in crate::janus_catalog) fn leases(
	items: &[Item],
	host: &crate::configuration::Server,
) -> Result<Vec<tokio::sync::OwnedRwLockReadGuard<()>>, StatusCode> {
	let names = items.iter().map(|i| &i.repo).collect::<std::collections::BTreeSet<_>>();
	names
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
		.collect()
}
