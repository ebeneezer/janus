// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Mutex, Value, json, throughput::History};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

mod recent;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Meter {
	pub bytes: AtomicU64,
	pub files: AtomicU64,
	pub recent: recent::Recent,
	pub stop: AtomicBool,
	pub waiting_for_repo: AtomicBool,
	transfer: Mutex<Option<(Instant, u64, History)>>,
}

impl Meter {
	/// Exclude admission time.
	pub fn begin(&self, total: u64) -> Instant {
		let now = Instant::now();
		*self.transfer.lock().unwrap() = Some((now, total, History::default()));
		now
	}
	pub fn sent(&self, bytes: u64) {
		if let Some((_, total, _)) = self.transfer.lock().unwrap().as_mut() {
			*total = bytes;
		}
	}
	pub fn check(&self) -> std::io::Result<()> {
		if self.stop.load(Relaxed) {
			return Err(std::io::Error::other("Stopped"));
		}
		Ok(())
	}
	pub fn sample(&self) -> Value {
		let mut v = self.snapshot(false);
		v["recent"] = self.recent.sample();
		v
	}
	pub fn finish(&self) -> Value {
		self.snapshot(true)
	}
	fn snapshot(&self, finish: bool) -> Value {
		let mut transfer = self.transfer.lock().unwrap();
		let stopping = !finish && self.stop.load(Relaxed);
		let Some((start, total, h)) = transfer.as_mut() else {
			return json!({"bytes":0,"files":0,"elapsed":0,"stopping":stopping,
				"waiting_for_repo":!finish && self.waiting_for_repo.load(Relaxed)});
		};
		let files = self.files.load(Relaxed);
		let bytes = self.bytes.load(Relaxed);
		let ms = start.elapsed().as_millis().max(1) as u64;
		let fps = h.update(ms, bytes, files, finish);
		let avg = bytes.saturating_mul(1000) / ms;
		let rate = if finish {
			avg
		} else {
			h.chart.last().copied().unwrap_or(avg)
		};
		json!({"bytes":bytes,"total":*total,"files":files,"rate":rate,
 "files_per_second":fps,"average":avg,"chart":h.chart,"range":h.range,"elapsed":ms,"stopping":stopping})
	}
}
