// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, BTreeMap, Remote, notice};
use std::{
	collections::btree_map::Entry,
	sync::{OnceLock, RwLock},
};
use tokio::sync::watch;

#[derive(Clone)]
pub(crate) struct Hub {
	links: Arc<RwLock<BTreeMap<String, Remote>>>,
	first: Arc<OnceLock<String>>,
	pub(super) availability: super::availability::Map,
	pub(super) revision: watch::Sender<u64>,
}
impl Default for Hub {
	fn default() -> Self {
		Self {
			links: Arc::default(),
			first: Arc::default(),
			availability: Arc::default(),
			revision: watch::channel(1).0,
		}
	}
}
impl Hub {
	pub fn add(&self, name: String, p: Remote) {
		let mut links = self.links.write().unwrap();
		let Entry::Vacant(slot) = links.entry(name.clone()) else {
			return;
		};
		self.first.get_or_init(|| name.clone());
		slot.insert(p.clone());
		drop(links);
		self.changed();
		tokio::spawn(super::subscription::listen(self.clone(), name, p));
	}
	pub fn peer(&self, name: &str) -> Option<Remote> {
		self.links.read().unwrap().get(name).cloned()
	}
	pub fn names(&self) -> Vec<String> {
		self.links.read().unwrap().keys().cloned().collect()
	}
	pub(super) fn changed(&self) {
		self.revision.send_modify(|v| *v += 1);
	}
	pub fn primary(&self) -> String {
		self.first.get().cloned().unwrap_or_default()
	}
	pub(super) async fn changes(
		axum::extract::State(h): axum::extract::State<Self>,
		axum::extract::Query(c): axum::extract::Query<notice::Cursor>,
	) -> super::Json<u64> {
		notice::wait(&h.revision, c.after).await
	}
}
