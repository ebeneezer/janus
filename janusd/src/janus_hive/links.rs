// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, BTreeMap, Remote};
use std::sync::{OnceLock, RwLock};
#[derive(Clone, Default)]
pub(crate) struct Hub {
	links: Arc<RwLock<BTreeMap<String, Remote>>>,
	first: Arc<OnceLock<String>>,
}
impl Hub {
	pub fn add(&self, name: String, p: Remote) {
		self.first.get_or_init(|| name.clone());
		self.links.write().unwrap().entry(name).or_insert(p);
	}
	pub fn peer(&self, name: &str) -> Option<Remote> {
		self.links.read().unwrap().get(name).cloned()
	}
	pub fn names(&self) -> Vec<String> {
		self.links.read().unwrap().keys().cloned().collect()
	}
	pub fn primary(&self) -> String {
		self.first.get().cloned().unwrap_or_default()
	}
}
