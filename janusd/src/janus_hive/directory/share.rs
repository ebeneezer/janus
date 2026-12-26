// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Directory, Json, Server, contact};

pub(in crate::janus_hive) fn share(c: &Server, app: axum::Router) -> axum::Router {
	let roots = c
		.replica_ca
		.iter()
		.filter(|(n, _)| c.replicas.contains_key(*n))
		.map(|(k, v)| (k.clone(), v.clone()))
		.collect();
	let (name, servers) = (c.name.clone(), c.replicas.clone());
	let dns = c.bind.as_deref().and_then(|a| a.parse().ok()).and_then(contact::local);
	app.route(
		"/api/hive/changes",
		axum::routing::get(crate::janus_hive::notice::changes),
	)
	.route(
		"/api/hive/servers",
		axum::routing::get(move || async move {
			let mut contacts = contact::known();
			contacts.retain(|k, _| servers.contains_key(k));
			if let Some(host) = dns {
				contacts.insert(name.clone(), host);
			}
			Json(Directory {
				name,
				servers,
				roots,
				contacts,
			})
		}),
	)
}
