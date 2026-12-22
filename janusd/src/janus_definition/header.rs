// SPDX-License-Identifier: GPL-3.0-or-later
use super::model::{Action, Definition};
use std::collections::BTreeSet;
impl Definition {
	pub fn header(&self, id: &str) -> serde_json::Value {
		let (kind, n, destination, repos, planned) = match &self.action {
			Action::Backup { paths, repo } => ("backup", paths.len(), repo, BTreeSet::from([repo]), None),
			Action::Restore { items, target } => {
				let names = items.iter().map(|i| &i.repo).collect();
				// Estimate only. The runner always plans against the pinned catalog.
				let size = items.iter().try_fold(0u64, |s, i| s.checked_add(i.bytes?));
				("restore", items.len(), target, names, size)
			}
		};
		serde_json::json!({"id":id,"name":self.name,"server":self.server,"kind":kind,"count":n,"destination":destination,"disabled":self.disabled,
 "start_ms":self.start_ms,"interval_minutes":self.interval_minutes,"calendar":self.calendar,"repos":repos,"planned":planned})
	}
}
