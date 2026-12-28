// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Telemetry, status::Status};
use crate::configuration::Server;
use tokio::{sync::watch, task::JoinHandle};
pub(crate) type Report = watch::Receiver<Status>;
pub(crate) struct Control {
	state: watch::Sender<Status>,
	period: watch::Sender<u64>,
	worker: Option<JoinHandle<()>>,
}
impl Control {
	pub(crate) fn new() -> Self {
		let secs = super::Settings::default().interval_seconds;
		Self {
			state: watch::channel(Status::new(false, secs)).0,
			period: watch::channel(secs).0,
			worker: None,
		}
	}
	pub(crate) fn report(&self) -> Report {
		self.state.subscribe()
	}
	pub(crate) async fn apply(&mut self, old: Option<&Server>, c: &Server, stats: &Telemetry) {
		let secs = c.indexer.interval_seconds;
		if old.is_some_and(|o| {
			o.database == c.database
				&& o.repositories == c.repositories
				&& o.repository_ids == c.repository_ids
				&& o.indexer.enabled == c.indexer.enabled
				&& o.borg_version == c.borg_version
		}) {
			if *self.period.borrow() != secs {
				self.period.send_replace(secs);
				self.state.borrow().interval(secs)
			}
			return;
		}
		if let Some(job) = self.worker.take() {
			job.abort();
			let _ = job.await;
		}
		self.period.send_replace(secs);
		let state = Status::new(c.indexer.enabled, secs);
		self.state.send_replace(state.clone());
		if !c.indexer.enabled {
			return;
		}
		let period = self.period.subscribe();
		let c = c.clone();
		let stats = stats.clone();
		self.worker = Some(tokio::spawn(super::events::run(c, state, stats, period)));
	}
}
