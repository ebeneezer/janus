// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Request, query::Catalog};
use crate::configuration::Server;
use serde_json::{Value, json};

pub(super) async fn list(c: &Server, db: &dyn Catalog, q: &Request) -> Value {
	let names: Vec<_> = c.repositories.keys().collect();
	let mut metrics = db.page(q).await.unwrap_or_else(|_| {
		tracing::warn!("repository totals unavailable");
		Value::Null
	});
	if let Some(map) = metrics.as_object_mut() {
		map.retain(|name, _| c.repositories.contains_key(name));
	}
	let erase: std::collections::BTreeMap<_, _> = crate::janus_host::managed(c)
		.map(|(n, (_, id))| {
			let token = crate::janus_host::confirmation(&n, &id);
			(n, token)
		})
		.collect();
	json!({"trash_days":c.backup.purge_days,"managed":erase.keys().collect::<Vec<_>>(),"erase":erase,"can_create":crate::janus_host::can_create(c),"borg_version":c.borg_version,"repositories":names,"metrics":metrics})
}
