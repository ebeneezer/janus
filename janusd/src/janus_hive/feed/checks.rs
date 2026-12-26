// SPDX-License-Identifier: GPL-3.0-or-later
//! Count only direct evidence from the named replica. Never expose fingerprints to browsers.
use super::Server;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct Checks {
	required: BTreeSet<String>,
	peers: BTreeMap<String, bool>,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(in crate::janus_hive) struct Report {
	confirmed: usize,
	total: usize,
	pending: Vec<String>,
}
impl Checks {
	pub(super) fn new(c: &Server) -> Self {
		Self {
			required: c.revoked.clone(),
			peers: c.replicas.keys().map(|n| (n.clone(), false)).collect(),
		}
	}
	pub(super) fn observe(&mut self, name: &str, list: &BTreeSet<String>) -> bool {
		let Some(confirmed) = self.peers.get_mut(name) else {
			return false;
		};
		let next = !self.required.is_empty() && self.required.is_subset(list);
		std::mem::replace(confirmed, next) != next
	}
	pub(super) fn report(&self) -> Option<Report> {
		if self.required.is_empty() || self.peers.values().all(|v| *v) {
			return None;
		}
		let confirmed = 1 + self.peers.values().filter(|v| **v).count();
		// Leave room for browser requests in the bounded event stream.
		let mut pending = vec![];
		let mut budget = 1200;
		for (name, _) in self.peers.iter().filter(|p| !p.1) {
			let bytes = serde_json::to_string(name).ok()?.len() + 1;
			if bytes > budget {
				break;
			}
			budget -= bytes;
			pending.push(name.clone());
		}
		Some(Report {
			confirmed,
			total: self.peers.len() + 1,
			pending,
		})
	}
}
#[cfg(test)]
mod tests;
