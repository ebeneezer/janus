// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Arc, BTreeMap, Remote, notice};
use std::{
	collections::btree_map::Entry,
	sync::{OnceLock, RwLock},
};
use tokio::sync::{Notify, watch};

type Link = (Remote, Arc<Notify>);
#[derive(Clone)]
pub(crate) struct Hub {
	links: Arc<RwLock<BTreeMap<String, Link>>>,
	first: Arc<OnceLock<String>>,
	pub(super) availability: super::availability::Map,
	pub(super) exclusions: super::availability::Exclusions,
	pub(super) prompts: super::browser::Map,
	pub(crate) revision: watch::Sender<u64>,
}
impl Default for Hub {
	fn default() -> Self {
		Self {
			links: Arc::default(),
			first: Arc::default(),
			availability: Arc::default(),
			exclusions: Arc::default(),
			prompts: Default::default(),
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
		slot.insert((p.clone(), Arc::default()));
		drop(links);
		self.changed();
		tokio::spawn(super::subscription::listen(self.clone(), name, p));
	}
	pub fn peer(&self, name: &str) -> Option<Remote> {
		self.links.read().unwrap().get(name).map(|(p, _)| p.clone())
	}
	/// The runner and task submissions share one wake signal per server.
	pub(crate) fn runner(&self, name: &str) -> Option<Link> {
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
