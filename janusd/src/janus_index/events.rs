// SPDX-License-Identifier: GPL-3.0-or-later
//! Coalesce per-repository changes without postponing periodic full inventory.
use super::{Telemetry, status::Status, watch::pass};
use crate::configuration::Server;
use std::{collections::BTreeSet, sync::Mutex};
use tokio::{
	sync::{Notify, watch},
	time::{Duration, Instant, sleep_until},
};
static DIRTY: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
static WAKE: Notify = Notify::const_new();
pub(crate) fn changed(name: &str) {
	let mut pending = DIRTY.lock().unwrap();
	if pending.len() >= 4096 {
		super::RECHECK.notify_one();
	} else if pending.insert(name.into()) {
		WAKE.notify_one();
	}
}
fn take() -> BTreeSet<String> {
	std::mem::take(&mut *DIRTY.lock().unwrap())
}
pub(super) async fn run(c: Server, state: Status, stats: Telemetry, mut period: watch::Receiver<u64>) {
	let mut full = true;
	let mut cache = super::source::Cache::default();
	let mut due = Instant::now();
	loop {
		let names = take();
		if full || Instant::now() >= due {
			let start = Instant::now();
			due = start + Duration::from_secs(*period.borrow_and_update());
			state.due(due);
			pass(&c, &state, &stats, None, &mut cache, !full && names.is_empty()).await;
			due = due.max(Instant::now() + Duration::from_secs(1));
			state.due(due);
		} else if !names.is_empty() {
			pass(&c, &state, &stats, Some(&names), &mut cache, false).await;
		}
		full = tokio::select! {
			 _=sleep_until(due)=>false,
			 _=super::RECHECK.notified()=>true,
			 _=WAKE.notified()=>false,
			 v=period.changed()=>if v.is_err(){break}else{true},
		};
	}
}
