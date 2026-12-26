// SPDX-License-Identifier: GPL-3.0-or-later
//! Only authenticated server streams supply prompts. A prompt ID never issues a browser cookie.
use super::{Arc, BTreeMap, Code, Hub, Json, State};
use serde::{Deserialize, Serialize};
use std::sync::RwLock;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Prompt {
	pub id: String,
	pub client: String,
	pub peer: String,
	pub code: String,
}
pub(super) type Map = Arc<RwLock<BTreeMap<String, Vec<Prompt>>>>;
mod decision;
pub(super) use decision::decide;

impl Hub {
	pub(super) fn prompts(&self, host: &str, rows: Vec<Prompt>) {
		let mut map = self.prompts.write().unwrap();
		if map.get(host).map(Vec::as_slice).unwrap_or_default() == rows {
			return;
		}
		if rows.is_empty() {
			map.remove(host);
		} else {
			map.insert(host.to_owned(), rows);
		}
		drop(map);
		self.changed()
	}
	pub(crate) fn requests(&self) -> Vec<Prompt> {
		let mut unique = BTreeMap::new();
		for p in self.prompts.read().unwrap().values().flatten() {
			unique.entry(p.id.clone()).or_insert_with(|| p.clone());
		}
		unique.into_values().collect()
	}
}
impl Hub {
	pub(crate) fn issuer(&self) -> Option<super::Remote> {
		let live = self.availability.read().ok()?;
		self
			.names()
			.into_iter()
			.find(|n| live.get(n).is_some_and(Option::is_some))
			.and_then(|n| self.peer(&n))
	}
}
