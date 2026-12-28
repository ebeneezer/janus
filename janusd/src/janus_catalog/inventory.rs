// SPDX-License-Identifier: GPL-3.0-or-later
//! Capture capabilities at configuration activation. Only SQL supplies catalog facts.
use super::{Request, query::Catalog};
use crate::configuration::Server;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Inventory {
	pub name: String,
	pub repos: BTreeSet<String>,
	settings: Value,
}
impl Inventory {
	pub fn new(c: &Server) -> Self {
		let repos: BTreeSet<_> = c.repositories.keys().cloned().collect();
		let erase: BTreeMap<_, _> = crate::janus_host::managed(c)
			.map(|(n, (_, id))| {
				let token = crate::janus_host::confirmation(&n, &id);
				(n, token)
			})
			.collect();
		let settings = json!({"trash_days":c.backup.purge_days,"managed":erase.keys().collect::<Vec<_>>(),
            "erase":erase,"can_create":crate::janus_host::can_create(c),"can_backup":c.borg_version.is_some(),
            "borg_version":c.borg_version,"repositories":repos});
		Self {
			name: c.name.clone(),
			repos,
			settings,
		}
	}
	pub async fn list(&self, db: &dyn Catalog, q: &Request) -> Value {
		let mut metrics = db.page(q).await.unwrap_or_else(|_| {
			tracing::warn!("repository totals unavailable");
			Value::Null
		});
		if let Some(map) = metrics.as_object_mut() {
			map.retain(|name, _| self.repos.contains(name));
		}
		let mut reply = self.settings.clone();
		reply["metrics"] = metrics;
		reply
	}
}
